import 'dart:typed_data';

import 'package:bot_toast/bot_toast.dart';
import 'package:file_selector/file_selector.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as path;
import 'package:repkg_studio/features/tasks/task_model.dart';
import 'package:repkg_studio/features/tasks/task_queue_provider.dart';
import 'package:repkg_studio/features/workbench/workbench_provider.dart';
import 'package:repkg_studio/src/rust/api/repkg.dart';
import 'package:repkg_studio/utils/tool.dart';

import 'inspector_provider.dart';

class InspectorView extends ConsumerStatefulWidget {
  const InspectorView({super.key});

  @override
  ConsumerState<InspectorView> createState() => _InspectorViewState();
}

class _InspectorViewState extends ConsumerState<InspectorView> {
  final TransformationController _transformController =
      TransformationController();
  String? _lastSyncedTarget;

  @override
  void dispose() {
    _transformController.dispose();
    super.dispose();
  }

  Future<void> _pickFile() async {
    const group = XTypeGroup(
      label: 'PKG / TEX',
      extensions: ['pkg', 'tex'],
    );
    final file = await openFile(acceptedTypeGroups: const [group]);
    if (file != null) {
      _transformController.value = Matrix4.identity();
      await ref.read(inspectorProvider.notifier).openFile(file.path);
    }
  }

  Future<void> _exportEntries({required bool onlyChecked}) async {
    final state = ref.read(inspectorProvider);
    final opened = state.openedPath;
    if (opened == null) return;

    final outDir = await getDirectoryPath();
    if (outDir == null) return;

    final queue = ref.read(taskQueueProvider.notifier);
    if (state.isStandaloneTex) {
      queue.enqueue([
        queue.createTask(
          title: path.basename(opened),
          sourcePath: opened,
          outputDir: outDir,
          mode: ExtractTaskMode.wallpaper,
          overwrite: true,
        ),
      ]);
      BotToast.showText(text: '已加入后台任务队列：导出纹理');
      return;
    }

    final targets = onlyChecked ? state.checkedPaths.toList() : <String>[];
    if (onlyChecked && targets.isEmpty) {
      BotToast.showText(text: '请先在左侧勾选要导出的条目');
      return;
    }

    queue.enqueue([
      queue.createTask(
        title: onlyChecked
            ? '${path.basename(opened)} (${targets.length} 项)'
            : path.basename(opened),
        sourcePath: opened,
        outputDir: outDir,
        mode: onlyChecked ? ExtractTaskMode.entries : ExtractTaskMode.project,
        entryPaths: targets,
        overwrite: true,
      ),
    ]);
    BotToast.showText(
      text: onlyChecked
          ? '已加入后台任务队列：导出 ${targets.length} 个条目'
          : '已加入后台任务队列：整包导出',
    );
  }

  @override
  Widget build(BuildContext context) {
    final wbTarget = ref.watch(
      workbenchProvider.select((s) => s.inspectorTargetPath),
    );
    if (wbTarget != null && wbTarget != _lastSyncedTarget) {
      _lastSyncedTarget = wbTarget;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted) return;
        _transformController.value = Matrix4.identity();
        ref.read(inspectorProvider.notifier).openFile(wbTarget);
      });
    }

    final state = ref.watch(inspectorProvider);
    final notifier = ref.read(inspectorProvider.notifier);
    final theme = Theme.of(context);

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 10),
          child: Row(
            children: [
              FilledButton.icon(
                onPressed: _pickFile,
                icon: const Icon(Icons.folder_open_rounded, size: 18),
                label: const Text('打开 .pkg / .tex'),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      state.openedPath ?? '未打开文件 — 点击左侧按钮或在壁纸库中选择壁纸预览',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                    if (state.pkgMagic != null)
                      Text(
                        '${state.pkgMagic} · 共 ${state.entries.length} 个文件（TEX ${state.entries.where((e) => e.isTex).length}）',
                        style: theme.textTheme.bodySmall?.copyWith(
                          color: theme.hintColor,
                        ),
                      ),
                  ],
                ),
              ),
              if (state.openedPath != null) ...[
                if (!state.isStandaloneTex) ...[
                  OutlinedButton.icon(
                    onPressed: state.checkedPaths.isEmpty
                        ? null
                        : () => _exportEntries(onlyChecked: true),
                    icon: const Icon(Icons.download_outlined, size: 16),
                    label: Text('导出已选 (${state.checkedPaths.length})'),
                  ),
                  const SizedBox(width: 8),
                ],
                FilledButton.tonalIcon(
                  onPressed: () => _exportEntries(onlyChecked: false),
                  icon: const Icon(Icons.unarchive_outlined, size: 16),
                  label: Text(state.isStandaloneTex ? '导出 PNG/GIF' : '导出整包'),
                ),
              ],
            ],
          ),
        ),
        Divider(height: 1, color: theme.dividerColor.withValues(alpha: 0.5)),
        Expanded(
          child: state.openedPath == null
              ? _EmptyInspector(onPickFile: _pickFile)
              : Row(
                  children: [
                    if (!state.isStandaloneTex) ...[
                      SizedBox(
                        width: 340,
                        child: _EntryListPane(
                          state: state,
                          notifier: notifier,
                          onSelectEntry: (entry) {
                            _transformController.value = Matrix4.identity();
                            notifier.selectEntry(entry);
                          },
                        ),
                      ),
                      VerticalDivider(
                        width: 1,
                        color: theme.dividerColor.withValues(alpha: 0.5),
                      ),
                    ],
                    Expanded(
                      child: _PreviewPane(
                        state: state,
                        transformController: _transformController,
                      ),
                    ),
                  ],
                ),
        ),
      ],
    );
  }
}

class _EmptyInspector extends StatelessWidget {
  final VoidCallback onPickFile;

  const _EmptyInspector({required this.onPickFile});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            Icons.layers_outlined,
            size: 56,
            color: theme.colorScheme.primary.withValues(alpha: 0.7),
          ),
          const SizedBox(height: 12),
          Text(
            '交互式 PKG / TEX 纹理浏览器',
            style: theme.textTheme.titleMedium?.copyWith(
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 6),
          Text(
            '纯 Rust 内存实时解码预览，无需先解包到磁盘',
            style: theme.textTheme.bodySmall?.copyWith(color: theme.hintColor),
          ),
          const SizedBox(height: 16),
          FilledButton.icon(
            onPressed: onPickFile,
            icon: const Icon(Icons.file_open_outlined, size: 18),
            label: const Text('选择 .pkg 或 .tex 文件'),
          ),
        ],
      ),
    );
  }
}

class _EntryListPane extends StatelessWidget {
  final InspectorState state;
  final InspectorNotifier notifier;
  final void Function(RepkgPkgEntry) onSelectEntry;

  const _EntryListPane({
    required this.state,
    required this.notifier,
    required this.onSelectEntry,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final entries = state.filteredEntries;

    if (state.isLoadingPkg) {
      return const Center(child: CircularProgressIndicator());
    }
    if (state.pkgError != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Text(
            state.pkgError!,
            style: TextStyle(color: theme.colorScheme.error),
          ),
        ),
      );
    }

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(10),
          child: Column(
            children: [
              TextField(
                decoration: InputDecoration(
                  hintText: '搜索包内路径...',
                  prefixIcon: const Icon(Icons.search_rounded, size: 18),
                  isDense: true,
                  border: OutlineInputBorder(
                    borderRadius: BorderRadius.circular(8),
                  ),
                ),
                onChanged: notifier.setSearchQuery,
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  FilterChip(
                    label: const Text('仅 .tex'),
                    selected: state.onlyTex,
                    onSelected: notifier.setOnlyTex,
                    visualDensity: VisualDensity.compact,
                  ),
                  const Spacer(),
                  TextButton(
                    onPressed: notifier.toggleCheckAllFiltered,
                    child: const Text('全选/反选'),
                  ),
                ],
              ),
            ],
          ),
        ),
        Divider(height: 1, color: theme.dividerColor.withValues(alpha: 0.5)),
        Expanded(
          child: ListView.builder(
            itemCount: entries.length,
            itemBuilder: (context, index) {
              final entry = entries[index];
              final selected = state.selectedEntryPath == entry.fullPath;
              final checked = state.checkedPaths.contains(entry.fullPath);
              return ListTile(
                dense: true,
                selected: selected,
                selectedTileColor: theme.colorScheme.primary.withValues(
                  alpha: 0.12,
                ),
                leading: Checkbox(
                  value: checked,
                  onChanged: (_) => notifier.toggleCheck(entry.fullPath),
                  visualDensity: VisualDensity.compact,
                ),
                title: Text(
                  '${entry.name}${entry.extension_}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(fontSize: 13),
                ),
                subtitle: Text(
                  '${entry.directory.isEmpty ? '/' : entry.directory} · ${formatSize(entry.length)}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontSize: 11, color: theme.hintColor),
                ),
                trailing: Icon(
                  entry.isTex
                      ? Icons.image_outlined
                      : Icons.insert_drive_file_outlined,
                  size: 16,
                  color: entry.isTex
                      ? theme.colorScheme.primary
                      : theme.hintColor,
                ),
                onTap: () => onSelectEntry(entry),
              );
            },
          ),
        ),
      ],
    );
  }
}

class _PreviewPane extends StatelessWidget {
  final InspectorState state;
  final TransformationController transformController;

  const _PreviewPane({
    required this.state,
    required this.transformController,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    if (state.isLoadingPreview) {
      return const Center(child: CircularProgressIndicator());
    }
    if (state.previewError != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Text(
            state.previewError!,
            textAlign: TextAlign.center,
            style: theme.textTheme.bodyMedium?.copyWith(color: theme.hintColor),
          ),
        ),
      );
    }

    final preview = state.preview;
    if (preview == null) {
      return Center(
        child: Text(
          '点击左侧 .tex 条目即可实时解码预览',
          style: theme.textTheme.bodyMedium?.copyWith(color: theme.hintColor),
        ),
      );
    }

    final isDark = theme.brightness == Brightness.dark;

    return Column(
      children: [
        Expanded(
          child: Stack(
            children: [
              Positioned.fill(
                child: CustomPaint(
                  painter: _CheckerboardPainter(isDark: isDark),
                ),
              ),
              if (preview.isVideo)
                Center(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(
                        Icons.movie_outlined,
                        size: 56,
                        color: theme.colorScheme.primary,
                      ),
                      const SizedBox(height: 8),
                      Text(
                        'MP4 视频纹理 (${preview.imageWidth} × ${preview.imageHeight})',
                        style: theme.textTheme.titleMedium,
                      ),
                      const SizedBox(height: 4),
                      Text(
                        '请点击右上角导出为 .mp4 后播放',
                        style: theme.textTheme.bodySmall,
                      ),
                    ],
                  ),
                )
              else
                Positioned.fill(
                  child: InteractiveViewer(
                    transformationController: transformController,
                    minScale: 0.1,
                    maxScale: 12.0,
                    boundaryMargin: const EdgeInsets.all(200),
                    child: Center(
                      child: Image.memory(
                        Uint8List.fromList(preview.previewBytes),
                        fit: BoxFit.contain,
                        gaplessPlayback: true,
                      ),
                    ),
                  ),
                ),
              Positioned(
                right: 12,
                top: 12,
                child: FloatingActionButton.small(
                  heroTag: 'reset_zoom',
                  tooltip: '重置缩放',
                  onPressed: () =>
                      transformController.value = Matrix4.identity(),
                  child: const Icon(Icons.fit_screen_rounded, size: 18),
                ),
              ),
            ],
          ),
        ),
        Divider(height: 1, color: theme.dividerColor.withValues(alpha: 0.5)),
        Container(
          width: double.infinity,
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
          color: theme.colorScheme.surfaceContainerLow,
          child: Wrap(
            spacing: 16,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              _MetaItem(
                label: '图像尺寸',
                value: '${preview.imageWidth} × ${preview.imageHeight}',
              ),
              _MetaItem(
                label: '纹理尺寸',
                value: '${preview.textureWidth} × ${preview.textureHeight}',
              ),
              _MetaItem(label: '格式', value: preview.format.toUpperCase()),
              _MetaItem(label: '输出类型', value: '.${preview.extension_}'),
              _MetaItem(label: 'Mipmaps', value: '${preview.mipmapCount}'),
              if (preview.isGif) const _MetaItem(label: '动画', value: 'GIF'),
            ],
          ),
        ),
      ],
    );
  }
}

class _MetaItem extends StatelessWidget {
  final String label;
  final String value;

  const _MetaItem({required this.label, required this.value});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          '$label: ',
          style: theme.textTheme.bodySmall?.copyWith(color: theme.hintColor),
        ),
        Text(
          value,
          style: theme.textTheme.bodySmall?.copyWith(
            fontWeight: FontWeight.w600,
          ),
        ),
      ],
    );
  }
}

class _CheckerboardPainter extends CustomPainter {
  final bool isDark;

  const _CheckerboardPainter({required this.isDark});

  @override
  void paint(Canvas canvas, Size size) {
    const double cell = 14;
    final paintA = Paint()
      ..color = isDark ? const Color(0xFF23252A) : const Color(0xFFF0F1F4);
    final paintB = Paint()
      ..color = isDark ? const Color(0xFF2D3037) : const Color(0xFFE2E4E9);

    canvas.drawRect(Offset.zero & size, paintA);
    for (double y = 0; y < size.height; y += cell) {
      final row = (y / cell).floor();
      for (double x = 0; x < size.width; x += cell) {
        final col = (x / cell).floor();
        if ((row + col).isOdd) {
          canvas.drawRect(Rect.fromLTWH(x, y, cell, cell), paintB);
        }
      }
    }
  }

  @override
  bool shouldRepaint(covariant _CheckerboardPainter oldDelegate) =>
      oldDelegate.isDark != isDark;
}
