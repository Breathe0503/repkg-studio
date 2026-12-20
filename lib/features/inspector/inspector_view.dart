import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/features/workbench/workbench_provider.dart';

class InspectorView extends ConsumerWidget {
  const InspectorView({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final target = ref.watch(workbenchProvider).inspectorTargetPath;
    final theme = Theme.of(context);

    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
              Icons.layers_outlined,
              size: 56,
              color: theme.colorScheme.primary,
            ),
            const SizedBox(height: 12),
            Text(
              '纹理浏览器 (PKG / TEX Inspector)',
              style: theme.textTheme.titleLarge?.copyWith(
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 8),
            Text(
              target != null
                  ? '待检查文件: $target\n（M3 将上线完整目录树、内存解码预览与单文件导出）'
                  : 'M3 将上线完整交互式 PKG/TEX 浏览器与拖拽预览',
              textAlign: TextAlign.center,
              style: theme.textTheme.bodyMedium?.copyWith(
                color: theme.hintColor,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
