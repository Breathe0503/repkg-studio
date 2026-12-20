import 'package:flutter_riverpod/flutter_riverpod.dart';

enum WorkbenchTab { library, inspector, tasks, settings }

class WorkbenchState {
  final WorkbenchTab activeTab;
  final bool detailDrawerOpen;
  final String? inspectorTargetPath;

  const WorkbenchState({
    this.activeTab = WorkbenchTab.library,
    this.detailDrawerOpen = true,
    this.inspectorTargetPath,
  });

  WorkbenchState copyWith({
    WorkbenchTab? activeTab,
    bool? detailDrawerOpen,
    String? inspectorTargetPath,
    bool clearInspectorTarget = false,
  }) {
    return WorkbenchState(
      activeTab: activeTab ?? this.activeTab,
      detailDrawerOpen: detailDrawerOpen ?? this.detailDrawerOpen,
      inspectorTargetPath: clearInspectorTarget
          ? null
          : (inspectorTargetPath ?? this.inspectorTargetPath),
    );
  }
}

class WorkbenchNotifier extends Notifier<WorkbenchState> {
  @override
  WorkbenchState build() => const WorkbenchState();

  void selectTab(WorkbenchTab tab) {
    state = state.copyWith(activeTab: tab);
  }

  void toggleDetailDrawer() {
    state = state.copyWith(detailDrawerOpen: !state.detailDrawerOpen);
  }

  void setDetailDrawerOpen(bool open) {
    state = state.copyWith(detailDrawerOpen: open);
  }

  void openInInspector(String filePath) {
    state = state.copyWith(
      activeTab: WorkbenchTab.inspector,
      inspectorTargetPath: filePath,
    );
  }
}

final workbenchProvider = NotifierProvider<WorkbenchNotifier, WorkbenchState>(
  WorkbenchNotifier.new,
);
