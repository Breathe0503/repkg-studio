import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as path;
import 'package:repkg_studio/src/rust/api/repkg.dart';
import 'package:repkg_studio/utils/storage.dart';
import 'package:repkg_studio/utils/tool.dart';

import 'task_model.dart';

const String _kMaxConcurrencyKey = 'taskMaxConcurrency';

class TaskQueueNotifier extends Notifier<TaskQueueState> {
  int _seq = 0;

  @override
  TaskQueueState build() {
    final saved = StorageUtil.getInt(_kMaxConcurrencyKey);
    final concurrency = (saved != null && saved >= 1 && saved <= 16)
        ? saved
        : 4;
    return TaskQueueState(maxConcurrency: concurrency);
  }

  Future<void> setMaxConcurrency(int value) async {
    final clamped = value.clamp(1, 16);
    state = state.copyWith(maxConcurrency: clamped);
    await StorageUtil.setInt(_kMaxConcurrencyKey, clamped);
    _pump();
  }

  void enqueue(List<ExtractTaskItem> items) {
    if (items.isEmpty) return;
    state = state.copyWith(tasks: [...items, ...state.tasks]);
    _pump();
  }

  ExtractTaskItem createTask({
    required String title,
    required String sourcePath,
    required String outputDir,
    required ExtractTaskMode mode,
    bool overwrite = false,
    bool excludeTexture = false,
    List<String> entryPaths = const [],
    bool singleDir = false,
    bool noTexConvert = false,
  }) {
    _seq += 1;
    return ExtractTaskItem(
      id: '${DateTime.now().microsecondsSinceEpoch}_$_seq',
      title: title,
      sourcePath: sourcePath,
      outputDir: outputDir,
      mode: mode,
      overwrite: overwrite,
      excludeTexture: excludeTexture,
      entryPaths: entryPaths,
      singleDir: singleDir,
      noTexConvert: noTexConvert,
      createdAt: DateTime.now(),
    );
  }

  void cancelTask(String id) {
    state = state.copyWith(
      tasks: [
        for (final t in state.tasks)
          if (t.id == id && t.status == TaskStatus.queued)
            t.copyWith(
              status: TaskStatus.cancelled,
              finishedAt: DateTime.now(),
            )
          else
            t,
      ],
    );
  }

  void cancelAllQueued() {
    final now = DateTime.now();
    state = state.copyWith(
      tasks: [
        for (final t in state.tasks)
          if (t.status == TaskStatus.queued)
            t.copyWith(status: TaskStatus.cancelled, finishedAt: now)
          else
            t,
      ],
    );
  }

  void retryTask(String id) {
    state = state.copyWith(
      tasks: [
        for (final t in state.tasks)
          if (t.id == id &&
              (t.status == TaskStatus.failed ||
                  t.status == TaskStatus.cancelled))
            t.copyWith(status: TaskStatus.queued, clearError: true)
          else
            t,
      ],
    );
    _pump();
  }

  void retryAllFailed() {
    state = state.copyWith(
      tasks: [
        for (final t in state.tasks)
          if (t.status == TaskStatus.failed)
            t.copyWith(status: TaskStatus.queued, clearError: true)
          else
            t,
      ],
    );
    _pump();
  }

  void clearFinished() {
    state = state.copyWith(
      tasks: state.tasks
          .where(
            (t) =>
                t.status == TaskStatus.queued || t.status == TaskStatus.running,
          )
          .toList(),
    );
  }

  void _pump() {
    while (state.runningCount < state.maxConcurrency) {
      final nextIndex = state.tasks.lastIndexWhere(
        (t) => t.status == TaskStatus.queued,
      );
      if (nextIndex == -1) break;
      final task = state.tasks[nextIndex];
      _updateTask(
        task.id,
        (t) => t.copyWith(
          status: TaskStatus.running,
          startedAt: DateTime.now(),
          clearError: true,
        ),
      );
      unawaited(_runTask(task));
    }
  }

  void _updateTask(
    String id,
    ExtractTaskItem Function(ExtractTaskItem) updater,
  ) {
    state = state.copyWith(
      tasks: [
        for (final t in state.tasks) if (t.id == id) updater(t) else t,
      ],
    );
  }

  Future<void> _runTask(ExtractTaskItem task) async {
    try {
      await Directory(task.outputDir).create(recursive: true);

      if (task.mode == ExtractTaskMode.entries) {
        final res = await repkgExtractEntries(
          pkgPath: task.sourcePath,
          entryPaths: task.entryPaths,
          outputDir: task.outputDir,
          singleDir: task.singleDir,
          overwrite: task.overwrite,
          noTexConvert: task.noTexConvert,
        );
        _updateTask(
          task.id,
          (t) => t.copyWith(
            status: TaskStatus.completed,
            extractedFiles: res.extractedFiles,
            convertedTextures: res.convertedTextures,
            skippedFiles: res.skippedFiles,
            finishedAt: DateTime.now(),
          ),
        );
      } else if (task.sourcePath.toLowerCase().endsWith('.pkg') ||
          task.sourcePath.toLowerCase().endsWith('.tex')) {
        final isProject = task.mode == ExtractTaskMode.project;
        final res = await repkgExtract(
          inputPath: task.sourcePath,
          outputDir: task.outputDir,
          onlyExts: (!isProject && !task.excludeTexture)
              ? const ['tex']
              : const [],
          ignoreExts: const [],
          singleDir: !isProject && !task.excludeTexture,
          copyProject: isProject,
          overwrite: task.overwrite,
          noTexConvert: task.noTexConvert,
        );
        _updateTask(
          task.id,
          (t) => t.copyWith(
            status: TaskStatus.completed,
            extractedFiles: res.extractedFiles,
            convertedTextures: res.convertedTextures,
            skippedFiles: res.skippedFiles,
            finishedAt: DateTime.now(),
          ),
        );
      } else if (task.sourcePath.toLowerCase().endsWith('.mp4')) {
        final fileName = path.basename(task.sourcePath);
        final targetPath = renameFile(path.join(task.outputDir, fileName));
        await File(task.sourcePath).copy(targetPath);
        _updateTask(
          task.id,
          (t) => t.copyWith(
            status: TaskStatus.completed,
            extractedFiles: 1,
            finishedAt: DateTime.now(),
          ),
        );
      } else if (await Directory(task.sourcePath).exists()) {
        int copied = 0;
        await for (final entity in Directory(task.sourcePath).list()) {
          if (entity is File) {
            final dst = renameFile(
              path.join(task.outputDir, path.basename(entity.path)),
            );
            await entity.copy(dst);
            copied += 1;
          }
        }
        _updateTask(
          task.id,
          (t) => t.copyWith(
            status: TaskStatus.completed,
            extractedFiles: copied,
            finishedAt: DateTime.now(),
          ),
        );
      } else {
        throw Exception('Unsupported target: ${task.sourcePath}');
      }
    } catch (e) {
      debugPrint('Task ${task.title} failed: $e');
      _updateTask(
        task.id,
        (t) => t.copyWith(
          status: TaskStatus.failed,
          errorMessage: e.toString(),
          finishedAt: DateTime.now(),
        ),
      );
    } finally {
      _pump();
    }
  }
}

final taskQueueProvider = NotifierProvider<TaskQueueNotifier, TaskQueueState>(
  TaskQueueNotifier.new,
);
