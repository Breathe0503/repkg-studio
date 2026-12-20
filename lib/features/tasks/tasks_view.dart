import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:url_launcher/url_launcher.dart';

import 'task_model.dart';
import 'task_queue_provider.dart';

class TasksView extends ConsumerWidget {
  const TasksView({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final queue = ref.watch(taskQueueProvider);
    final notifier = ref.read(taskQueueProvider.notifier);
    final theme = Theme.of(context);
    final colorScheme = theme.colorScheme;

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                '任务队列',
                style: theme.textTheme.headlineSmall?.copyWith(
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(width: 12),
              _StatChip(
                label: '运行中 ${queue.runningCount}',
                color: colorScheme.primary,
              ),
              const SizedBox(width: 8),
              _StatChip(
                label: '排队中 ${queue.queuedCount}',
                color: Colors.amber.shade700,
              ),
              const SizedBox(width: 8),
              _StatChip(
                label: '已完成 ${queue.completedCount}',
                color: Colors.green.shade600,
              ),
              const SizedBox(width: 8),
              _StatChip(
                label: '失败 ${queue.failedCount}',
                color: colorScheme.error,
              ),
              const Spacer(),
              Text('并发数:', style: theme.textTheme.bodySmall),
              const SizedBox(width: 6),
              DropdownButton<int>(
                value: queue.maxConcurrency,
                underline: const SizedBox.shrink(),
                items: [1, 2, 4, 6, 8, 12]
                    .map(
                      (n) => DropdownMenuItem(
                        value: n,
                        child: Text('$n'),
                      ),
                    )
                    .toList(),
                onChanged: (val) {
                  if (val != null) notifier.setMaxConcurrency(val);
                },
              ),
              const SizedBox(width: 8),
              if (queue.failedCount > 0)
                OutlinedButton.icon(
                  onPressed: notifier.retryAllFailed,
                  icon: const Icon(Icons.refresh_rounded, size: 16),
                  label: const Text('重试失败'),
                ),
              if (queue.queuedCount > 0) ...[
                const SizedBox(width: 8),
                OutlinedButton.icon(
                  onPressed: notifier.cancelAllQueued,
                  icon: const Icon(Icons.stop_circle_outlined, size: 16),
                  label: const Text('取消排队'),
                ),
              ],
              if (queue.completedCount > 0 || queue.failedCount > 0) ...[
                const SizedBox(width: 8),
                TextButton.icon(
                  onPressed: notifier.clearFinished,
                  icon: const Icon(Icons.cleaning_services_outlined, size: 16),
                  label: const Text('清理已结束'),
                ),
              ],
            ],
          ),
          const SizedBox(height: 12),
          if (queue.activeCount > 0)
            ClipRRect(
              borderRadius: BorderRadius.circular(4),
              child: const LinearProgressIndicator(minHeight: 4),
            ),
          const SizedBox(height: 12),
          Expanded(
            child: queue.tasks.isEmpty
                ? Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Icon(
                          Icons.inbox_outlined,
                          size: 48,
                          color: theme.hintColor,
                        ),
                        const SizedBox(height: 8),
                        Text(
                          '暂无提取任务，在壁纸库或纹理浏览器发起提取后会显示在这里',
                          style: theme.textTheme.bodyMedium?.copyWith(
                            color: theme.hintColor,
                          ),
                        ),
                      ],
                    ),
                  )
                : ListView.separated(
                    itemCount: queue.tasks.length,
                    separatorBuilder: (_, _) => const SizedBox(height: 8),
                    itemBuilder: (context, index) {
                      final task = queue.tasks[index];
                      return _TaskCard(task: task);
                    },
                  ),
          ),
        ],
      ),
    );
  }
}

class _StatChip extends StatelessWidget {
  final String label;
  final Color color;

  const _StatChip({required this.label, required this.color});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(999),
      ),
      child: Text(
        label,
        style: TextStyle(
          color: color,
          fontSize: 12,
          fontWeight: FontWeight.w500,
        ),
      ),
    );
  }
}

class _TaskCard extends ConsumerWidget {
  final ExtractTaskItem task;

  const _TaskCard({required this.task});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final notifier = ref.read(taskQueueProvider.notifier);
    final theme = Theme.of(context);
    final (icon, color, statusText) = switch (task.status) {
      TaskStatus.queued => (
          Icons.schedule_rounded,
          Colors.amber.shade700,
          '排队中',
        ),
      TaskStatus.running => (
          Icons.sync_rounded,
          theme.colorScheme.primary,
          '提取中',
        ),
      TaskStatus.completed => (
          Icons.check_circle_rounded,
          Colors.green.shade600,
          '已完成',
        ),
      TaskStatus.failed => (
          Icons.error_rounded,
          theme.colorScheme.error,
          '失败',
        ),
      TaskStatus.cancelled => (
          Icons.cancel_rounded,
          theme.hintColor,
          '已取消',
        ),
    };

    final modeLabel = switch (task.mode) {
      ExtractTaskMode.wallpaper => '壁纸',
      ExtractTaskMode.project => '项目',
      ExtractTaskMode.entries => '指定条目',
    };

    return Card(
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: theme.dividerColor.withValues(alpha: 0.6)),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                if (task.status == TaskStatus.running)
                  SizedBox(
                    width: 18,
                    height: 18,
                    child: CircularProgressIndicator(
                      strokeWidth: 2,
                      color: color,
                    ),
                  )
                else
                  Icon(icon, size: 18, color: color),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    task.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.titleSmall?.copyWith(
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 8,
                    vertical: 2,
                  ),
                  decoration: BoxDecoration(
                    color: theme.colorScheme.surfaceContainerHighest,
                    borderRadius: BorderRadius.circular(6),
                  ),
                  child: Text(modeLabel, style: theme.textTheme.labelSmall),
                ),
                const SizedBox(width: 8),
                Text(
                  statusText,
                  style: TextStyle(
                    color: color,
                    fontSize: 12,
                    fontWeight: FontWeight.w500,
                  ),
                ),
                const SizedBox(width: 8),
                if (task.status == TaskStatus.queued)
                  IconButton(
                    tooltip: '取消',
                    icon: const Icon(Icons.close_rounded, size: 18),
                    onPressed: () => notifier.cancelTask(task.id),
                  ),
                if (task.status == TaskStatus.failed ||
                    task.status == TaskStatus.cancelled)
                  IconButton(
                    tooltip: '重试',
                    icon: const Icon(Icons.refresh_rounded, size: 18),
                    onPressed: () => notifier.retryTask(task.id),
                  ),
                if (task.status == TaskStatus.completed)
                  IconButton(
                    tooltip: '打开输出目录',
                    icon: const Icon(Icons.folder_open_rounded, size: 18),
                    onPressed: () async {
                      if (await Directory(task.outputDir).exists()) {
                        await launchUrl(Uri.directory(task.outputDir));
                      }
                    },
                  ),
              ],
            ),
            const SizedBox(height: 4),
            Row(
              children: [
                Expanded(
                  child: Text(
                    task.outputDir,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.bodySmall?.copyWith(
                      color: theme.hintColor,
                    ),
                  ),
                ),
                if (task.status == TaskStatus.completed)
                  Text(
                    '文件 ${task.extractedFiles} · 纹理 ${task.convertedTextures}'
                    '${task.duration != null ? ' · ${(task.duration!.inMilliseconds / 1000).toStringAsFixed(2)}s' : ''}',
                    style: theme.textTheme.bodySmall?.copyWith(
                      color: theme.hintColor,
                    ),
                  ),
              ],
            ),
            if (task.errorMessage != null && task.errorMessage!.isNotEmpty) ...[
              const SizedBox(height: 6),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: theme.colorScheme.error.withValues(alpha: 0.08),
                  borderRadius: BorderRadius.circular(6),
                ),
                child: SelectableText(
                  task.errorMessage!,
                  style: TextStyle(
                    color: theme.colorScheme.error,
                    fontSize: 12,
                  ),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
