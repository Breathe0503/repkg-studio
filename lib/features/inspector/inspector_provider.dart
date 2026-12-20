import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/src/rust/api/repkg.dart';

class InspectorState {
  final String? openedPath;
  final bool isStandaloneTex;
  final String? pkgMagic;
  final List<RepkgPkgEntry> entries;
  final bool isLoadingPkg;
  final String? pkgError;
  final String searchQuery;
  final bool onlyTex;
  final Set<String> checkedPaths;
  final String? selectedEntryPath;
  final bool isLoadingPreview;
  final RepkgTexPreview? preview;
  final String? previewError;

  const InspectorState({
    this.openedPath,
    this.isStandaloneTex = false,
    this.pkgMagic,
    this.entries = const [],
    this.isLoadingPkg = false,
    this.pkgError,
    this.searchQuery = '',
    this.onlyTex = false,
    this.checkedPaths = const {},
    this.selectedEntryPath,
    this.isLoadingPreview = false,
    this.preview,
    this.previewError,
  });

  List<RepkgPkgEntry> get filteredEntries {
    final q = searchQuery.trim().toLowerCase();
    return entries.where((e) {
      if (onlyTex && !e.isTex) return false;
      if (q.isNotEmpty && !e.fullPath.toLowerCase().contains(q)) return false;
      return true;
    }).toList();
  }

  InspectorState copyWith({
    String? openedPath,
    bool? isStandaloneTex,
    String? pkgMagic,
    bool clearPkgMagic = false,
    List<RepkgPkgEntry>? entries,
    bool? isLoadingPkg,
    String? pkgError,
    bool clearPkgError = false,
    String? searchQuery,
    bool? onlyTex,
    Set<String>? checkedPaths,
    String? selectedEntryPath,
    bool clearSelectedEntry = false,
    bool? isLoadingPreview,
    RepkgTexPreview? preview,
    bool clearPreview = false,
    String? previewError,
    bool clearPreviewError = false,
  }) {
    return InspectorState(
      openedPath: openedPath ?? this.openedPath,
      isStandaloneTex: isStandaloneTex ?? this.isStandaloneTex,
      pkgMagic: clearPkgMagic ? null : (pkgMagic ?? this.pkgMagic),
      entries: entries ?? this.entries,
      isLoadingPkg: isLoadingPkg ?? this.isLoadingPkg,
      pkgError: clearPkgError ? null : (pkgError ?? this.pkgError),
      searchQuery: searchQuery ?? this.searchQuery,
      onlyTex: onlyTex ?? this.onlyTex,
      checkedPaths: checkedPaths ?? this.checkedPaths,
      selectedEntryPath: clearSelectedEntry
          ? null
          : (selectedEntryPath ?? this.selectedEntryPath),
      isLoadingPreview: isLoadingPreview ?? this.isLoadingPreview,
      preview: clearPreview ? null : (preview ?? this.preview),
      previewError: clearPreviewError
          ? null
          : (previewError ?? this.previewError),
    );
  }
}

class InspectorNotifier extends Notifier<InspectorState> {
  @override
  InspectorState build() => const InspectorState();

  void setSearchQuery(String value) {
    state = state.copyWith(searchQuery: value);
  }

  void setOnlyTex(bool value) {
    state = state.copyWith(onlyTex: value);
  }

  void toggleCheck(String fullPath) {
    final next = Set<String>.from(state.checkedPaths);
    if (!next.remove(fullPath)) {
      next.add(fullPath);
    }
    state = state.copyWith(checkedPaths: next);
  }

  void toggleCheckAllFiltered() {
    final filtered = state.filteredEntries.map((e) => e.fullPath).toSet();
    final allSelected =
        filtered.isNotEmpty && filtered.every(state.checkedPaths.contains);
    final next = Set<String>.from(state.checkedPaths);
    if (allSelected) {
      next.removeAll(filtered);
    } else {
      next.addAll(filtered);
    }
    state = state.copyWith(checkedPaths: next);
  }

  Future<void> openFile(String filePath) async {
    final lower = filePath.toLowerCase();
    if (lower.endsWith('.tex')) {
      state = InspectorState(
        openedPath: filePath,
        isStandaloneTex: true,
        isLoadingPreview: true,
      );
      try {
        final preview = await repkgDecodeTexPreview(texFilePath: filePath);
        state = state.copyWith(
          isLoadingPreview: false,
          preview: preview,
          clearPreviewError: true,
        );
      } catch (e) {
        state = state.copyWith(
          isLoadingPreview: false,
          previewError: e.toString(),
          clearPreview: true,
        );
      }
      return;
    }

    state = InspectorState(
      openedPath: filePath,
      isStandaloneTex: false,
      isLoadingPkg: true,
    );
    try {
      final info = await repkgInspectPkg(pkgPath: filePath);
      state = state.copyWith(
        isLoadingPkg: false,
        pkgMagic: info.magic,
        entries: info.entries,
        clearPkgError: true,
      );
      final firstTex = info.entries.where((e) => e.isTex).firstOrNull;
      if (firstTex != null) {
        await selectEntry(firstTex);
      }
    } catch (e) {
      state = state.copyWith(
        isLoadingPkg: false,
        pkgError: e.toString(),
      );
    }
  }

  Future<void> selectEntry(RepkgPkgEntry entry) async {
    final pkgPath = state.openedPath;
    if (pkgPath == null) return;

    if (!entry.isTex) {
      state = state.copyWith(
        selectedEntryPath: entry.fullPath,
        isLoadingPreview: false,
        clearPreview: true,
        previewError: '该文件不是 .tex 纹理（${entry.extension_}），可直接勾选后导出查看',
      );
      return;
    }

    state = state.copyWith(
      selectedEntryPath: entry.fullPath,
      isLoadingPreview: true,
      clearPreviewError: true,
    );
    try {
      final preview = await repkgDecodeTexPreview(
        pkgPath: pkgPath,
        entryPath: entry.fullPath,
      );
      state = state.copyWith(
        isLoadingPreview: false,
        preview: preview,
        clearPreviewError: true,
      );
    } catch (e) {
      state = state.copyWith(
        isLoadingPreview: false,
        previewError: e.toString(),
        clearPreview: true,
      );
    }
  }
}

final inspectorProvider = NotifierProvider<InspectorNotifier, InspectorState>(
  InspectorNotifier.new,
);
