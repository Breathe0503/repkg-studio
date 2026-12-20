import 'dart:io';

import 'package:bot_toast/bot_toast.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as path;
import 'package:repkg_studio/features/tasks/task_model.dart';
import 'package:repkg_studio/features/tasks/task_queue_provider.dart';
import 'package:repkg_studio/models/enums.dart';
import 'package:repkg_studio/models/wallpaper.dart';
import 'package:repkg_studio/provider/setting.dart';
import 'package:repkg_studio/provider/system.dart';
import 'package:repkg_studio/provider/wallpaper.dart';
import 'package:repkg_studio/utils/tool.dart';

import 'base.dart';
import 'toast.dart';

Future<void> extractProject(
  WidgetRef ref,
  List<WallpaperInfo> wallpapers,
) async {
  bool useProjectPath = ref.watch(useProjectPathProvider);
  ExtractType extractType = ref.watch(currentExtractTypeProvider);
  if (useProjectPath || extractType.isProject) {
    if (!await checkProjectPath(ref, true)) return;
  } else {
    if (!await checkExportPath(ref, true)) return;
  }

  final String basePath = useProjectPath || extractType.isProject
      ? ref.watch(projectPathProvider)!
      : ref.watch(exportPathProvider)!;
  if (!await Directory(basePath).exists()) {
    return projectNoExistToast(basePath);
  }

  final bool useTitleName = ref.watch(useTitleNameProvider);
  final bool overwrite = ref.watch(replaceFileProvider);
  final queue = ref.read(taskQueueProvider.notifier);

  final tasks = <ExtractTaskItem>[];
  int skipped = 0;
  for (final wallpaper in wallpapers) {
    if (!wallpaper.target.toLowerCase().endsWith('.pkg')) {
      skipped += 1;
      continue;
    }
    final subDir = useTitleName ? renameFolder(wallpaper.title) : wallpaper.id;
    final outPath = path.join(basePath, subDir);
    tasks.add(
      queue.createTask(
        title: wallpaper.title,
        sourcePath: wallpaper.target,
        outputDir: outPath,
        mode: ExtractTaskMode.project,
        overwrite: overwrite,
      ),
    );
  }

  if (tasks.isEmpty) {
    BotToast.showText(text: '没有可提取为项目的场景壁纸（已跳过 $skipped 项）');
    return;
  }

  queue.enqueue(tasks);
  BotToast.showText(
    text: '已加入后台任务队列：${tasks.length} 个项目${skipped > 0 ? '（跳过 $skipped 项非 PKG）' : ''}',
  );
}

Future<void> exportCurrentProject(
  WidgetRef ref,
  WallpaperInfo wallpaper,
) async {
  await extractProject(ref, [wallpaper]);
}

Future<void> extractWallpapers(
  WidgetRef ref,
  List<WallpaperInfo> wallpapers,
) async {
  if (!await checkExportPath(ref, true)) return;
  final String outPath = ref.watch(exportPathProvider)!;
  final Directory outDir = Directory(outPath);
  if (!await outDir.exists()) await outDir.create(recursive: true);

  final bool overwrite = ref.watch(replaceFileProvider);
  final bool excludeTexture = ref.watch(excludeTextureProvider);
  final queue = ref.read(taskQueueProvider.notifier);

  final tasks = <ExtractTaskItem>[];
  for (final wallpaper in wallpapers) {
    if (wallpaper.target.isEmpty) continue;
    tasks.add(
      queue.createTask(
        title: wallpaper.title,
        sourcePath: wallpaper.target,
        outputDir: outPath,
        mode: ExtractTaskMode.wallpaper,
        overwrite: overwrite,
        excludeTexture: excludeTexture,
      ),
    );
  }

  if (tasks.isEmpty) return;

  queue.enqueue(tasks);
  BotToast.showText(text: '已加入后台任务队列：${tasks.length} 个壁纸');
}

Future<void> extractCurrent(WidgetRef ref, WallpaperInfo wallpaper) async {
  await extractWallpapers(ref, [wallpaper]);
}

Future<void> extractChecked(WidgetRef ref) async {
  List<WallpaperInfo> wallpapers = ref.watch(checkedWallpaperListProvider);
  ExtractType extractType = ref.watch(currentExtractTypeProvider);
  if (extractType.isWallpaper) {
    await extractWallpapers(ref, wallpapers);
  } else {
    await extractProject(ref, wallpapers);
  }
}

Future<void> extractAll(WidgetRef ref) async {
  List<WallpaperInfo> wallpapers = ref.watch(filterWallpaperListProvider);
  ExtractType extractType = ref.watch(currentExtractTypeProvider);
  if (extractType.isWallpaper) {
    await extractWallpapers(ref, wallpapers);
  } else {
    await extractProject(ref, wallpapers);
  }
}
