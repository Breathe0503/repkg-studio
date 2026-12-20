import 'dart:io';

import 'package:easy_localization/easy_localization.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/constants/keys.dart';
import 'package:repkg_studio/cores/toast.dart';
import 'package:repkg_studio/models/enums.dart';
import 'package:repkg_studio/models/error.dart';
import 'package:repkg_studio/models/wallpaper.dart';
import 'package:repkg_studio/provider/system.dart';
import 'package:repkg_studio/provider/wallpaper.dart';
import 'package:repkg_studio/src/rust/api/steam.dart';
import 'package:repkg_studio/utils/info.dart';
import 'package:repkg_studio/utils/storage.dart';

Future<String?> getWallpaperPath() async {
  final wallpaperPath = await detectWallpaperPathRust();
  await _handleStorageLogic(wallpaperPath);
  return wallpaperPath;
}

Future<void> _handleStorageLogic(String? wallpaperPath) async {
  if (wallpaperPath != null) {
    String? acfPath = getAcfPath(wallpaperPath);
    if (acfPath != null) await StorageUtil.setString(AppKeys.acfPath, acfPath);
    String projectPath = projectDefaultPath(wallpaperPath);
    await StorageUtil.setString(AppKeys.projectPath, projectPath);
  }
}

Future<List<WallpaperInfo>> getAllFile(WidgetRef ref) async {
  String? wallpaperPath = ref.watch(wallpaperPathProvider);
  if (wallpaperPath == null) {
    wallpaperPath = await getWallpaperPath();
    ref.read(wallpaperPathProvider.notifier).update(wallpaperPath);
  }
  CurrentState currentState = ref.read(currentStateProvider.notifier);
  currentState.update(RunState.initial);
  List<WallpaperInfo> wallpapers = [];
  try {
    wallpapers = await getAllWallpaper(ref, wallpaperPath);
    currentState.update(RunState.complete);
  } catch (e) {
    showErrorView([
      ErrorInfo(
        wallpaper: null,
        message: '${tr(AppI10n.errorGetWallpaperFailed)} $e',
      ),
    ]);
  }
  if (wallpapers.isEmpty) currentState.update(RunState.empty);
  return wallpapers;
}

Future<List<WallpaperInfo>> getAllWallpaper(
  WidgetRef ref,
  String? folderPath,
) async {
  if (folderPath == null || !(await Directory(folderPath).exists())) return [];

  final bool useAcf = StorageUtil.getNullBool(AppKeys.useAcfInfo) ?? true;
  final String? acfPath = useAcf ? StorageUtil.getString(AppKeys.acfPath) : null;

  final scanned = await scanWallpapersRust(
    wallpaperDir: folderPath,
    acfPath: acfPath,
  );

  DateTime? earliestDate;
  final wallpapers = <WallpaperInfo>[];
  for (final item in scanned) {
    final created = DateTime.fromMillisecondsSinceEpoch(
      item.modifiedTimestamp.toInt() * 1000,
    );
    if (earliestDate == null || created.isBefore(earliestDate)) {
      earliestDate = created;
    }
    wallpapers.add(
      WallpaperInfo(
        id: item.id,
        title: item.title,
        contentRating: item.contentRating.toLowerCase(),
        tags: item.tags,
        previews: item.previewPath,
        type: item.wallpaperType.toLowerCase(),
        updateTime: item.updatedTimestamp.toInt() > 0
            ? item.updatedTimestamp.toInt()
            : null,
        createTime: created,
        target: item.targetPath,
        size: item.sizeBytes.toInt(),
        folder: item.folderPath,
      ),
    );
  }

  if (earliestDate != null) {
    final earliestDateStr = earliestDate.toString().substring(0, 10);
    ref.read(earliestTimeProvider.notifier).update(earliestDateStr);
  }
  return wallpapers;
}

Future<void> refreshWallpaper(WidgetRef ref) async {
  ref.read(wallpaperListProvider.notifier).clear();
  List<WallpaperInfo> wallpapers = await getAllFile(ref);
  ref.read(wallpaperListProvider.notifier).addAll(wallpapers);
}
