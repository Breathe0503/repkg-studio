import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/features/inspector/inspector_view.dart';
import 'package:repkg_studio/features/tasks/task_queue_provider.dart';
import 'package:repkg_studio/features/tasks/tasks_view.dart';
import 'package:repkg_studio/features/workbench/workbench_provider.dart';
import 'package:repkg_studio/views/setting/setting.dart';
import 'package:repkg_studio/views/title_bar/window_title_bar.dart';
import 'package:window_manager/window_manager.dart';

import 'bottom/bottom.dart';
import 'content/content.dart';
import 'side.dart';
import 'top/top.dart';

class HomeView extends ConsumerWidget {
  const HomeView({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wb = ref.watch(workbenchProvider);
    final wbNotifier = ref.read(workbenchProvider.notifier);
    final activeTasks = ref.watch(
      taskQueueProvider.select((s) => s.activeCount),
    );
    final theme = Theme.of(context);

    return DragToResizeArea(
      child: Scaffold(
        backgroundColor: theme.scaffoldBackgroundColor,
        body: Column(
          children: [
            const WindowTitleBar(),
            Divider(height: 1, color: theme.dividerColor.withValues(alpha: 0.5)),
            Expanded(
              child: Row(
                children: [
                  NavigationRail(
                    selectedIndex: wb.activeTab.index,
                    onDestinationSelected: (idx) =>
                        wbNotifier.selectTab(WorkbenchTab.values[idx]),
                    labelType: NavigationRailLabelType.all,
                    minWidth: 68,
                    backgroundColor: theme.brightness == Brightness.dark
                        ? const Color(0xFF1B1C20)
                        : const Color(0xFFF6F7FA),
                    destinations: [
                      const NavigationRailDestination(
                        icon: Icon(Icons.wallpaper_outlined),
                        selectedIcon: Icon(Icons.wallpaper_rounded),
                        label: Text('壁纸库'),
                      ),
                      const NavigationRailDestination(
                        icon: Icon(Icons.layers_outlined),
                        selectedIcon: Icon(Icons.layers_rounded),
                        label: Text('浏览器'),
                      ),
                      NavigationRailDestination(
                        icon: Badge(
                          isLabelVisible: activeTasks > 0,
                          label: Text('$activeTasks'),
                          child: const Icon(Icons.downloading_outlined),
                        ),
                        selectedIcon: Badge(
                          isLabelVisible: activeTasks > 0,
                          label: Text('$activeTasks'),
                          child: const Icon(Icons.downloading_rounded),
                        ),
                        label: const Text('任务'),
                      ),
                      const NavigationRailDestination(
                        icon: Icon(Icons.settings_outlined),
                        selectedIcon: Icon(Icons.settings_rounded),
                        label: Text('设置'),
                      ),
                    ],
                  ),
                  VerticalDivider(
                    width: 1,
                    color: theme.dividerColor.withValues(alpha: 0.5),
                  ),
                  Expanded(
                    child: IndexedStack(
                      index: wb.activeTab.index,
                      children: [
                        Row(
                          children: [
                            Expanded(
                              child: Column(
                                children: [
                                  TopView(),
                                  ContentView(),
                                  BottomView(),
                                ],
                              ),
                            ),
                            if (wb.detailDrawerOpen) SideView(),
                          ],
                        ),
                        const InspectorView(),
                        const TasksView(),
                        const SettingPanelView(),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
