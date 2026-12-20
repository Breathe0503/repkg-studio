import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/constants/strings.dart';
import 'package:repkg_studio/features/tasks/task_queue_provider.dart';
import 'package:repkg_studio/features/workbench/workbench_provider.dart';
import 'package:repkg_studio/views/title_bar/window_btn_group.dart';
import 'package:window_manager/window_manager.dart';

class WindowTitleBar extends ConsumerWidget {
  const WindowTitleBar({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wb = ref.watch(workbenchProvider);
    final wbNotifier = ref.read(workbenchProvider.notifier);
    final activeTasks = ref.watch(
      taskQueueProvider.select((s) => s.activeCount),
    );
    final theme = Theme.of(context);

    return DragToMoveArea(
      child: SizedBox(
        height: 36.0,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            const SizedBox(width: 10),
            Image.asset('assets/images/logo.png', width: 20, height: 20),
            const SizedBox(width: 6),
            Text(
              AppStrings.appName,
              style: theme.textTheme.titleSmall?.copyWith(
                fontSize: 13,
                fontWeight: FontWeight.w600,
              ),
            ),
            const Spacer(),
            if (activeTasks > 0) ...[
              InkWell(
                borderRadius: BorderRadius.circular(999),
                onTap: () => wbNotifier.selectTab(WorkbenchTab.tasks),
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 10,
                    vertical: 3,
                  ),
                  decoration: BoxDecoration(
                    color: theme.colorScheme.primary.withValues(alpha: 0.14),
                    borderRadius: BorderRadius.circular(999),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      SizedBox(
                        width: 12,
                        height: 12,
                        child: CircularProgressIndicator(
                          strokeWidth: 1.8,
                          color: theme.colorScheme.primary,
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text(
                        '后台提取中 ($activeTasks)',
                        style: TextStyle(
                          fontSize: 11,
                          color: theme.colorScheme.primary,
                          fontWeight: FontWeight.w500,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(width: 6),
            ],
            if (wb.activeTab == WorkbenchTab.library)
              IconButton(
                tooltip: wb.detailDrawerOpen ? '折叠详情栏' : '展开详情栏',
                iconSize: 18,
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                onPressed: wbNotifier.toggleDetailDrawer,
                icon: Icon(
                  wb.detailDrawerOpen
                      ? Icons.view_sidebar_rounded
                      : Icons.view_sidebar_outlined,
                ),
              ),
            WindowBtnGroup(),
          ],
        ),
      ),
    );
  }
}
