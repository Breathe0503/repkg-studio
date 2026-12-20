import 'dart:convert';
import 'dart:io';

import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as path;
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/constants/keys.dart';
import 'package:repkg_studio/constants/strings.dart';
import 'package:repkg_studio/cores/toast.dart';
import 'package:repkg_studio/models/acf.dart';
import 'package:repkg_studio/models/enums.dart';
import 'package:repkg_studio/models/error.dart';
import 'package:repkg_studio/models/wallpaper.dart';
import 'package:repkg_studio/provider/system.dart';
import 'package:repkg_studio/provider/wallpaper.dart';
import 'package:repkg_studio/src/rust/api/steam.dart';
import 'package:repkg_studio/utils/info.dart';
import 'package:repkg_studio/utils/parse_acf.dart';
import 'package:repkg_studio/utils/storage.dart';

Future<String?> getWallpaperPath() async {
  final wallpaperPath = await detectWallpaperPathRust();
  await _handleStorageLogic(wallpaperPath);
  return wallpaperPath;
}

/// 处理存储相关的逻辑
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

Future<List<AcfInfo>> getAcfInfo() async {
  List<AcfInfo> acfInfoList = [];
  bool getInfo = StorageUtil.getNullBool(AppKeys.useAcfInfo) ?? true;
  if (!getInfo) return acfInfoList;
  String? acfPath = StorageUtil.getString(AppKeys.acfPath);
  if (acfPath == null) return acfInfoList;
  if (!(await File(acfPath).exists())) return acfInfoList;
  Map<String, dynamic> content = await parseAcf(acfPath);
  if (content.isEmpty) return acfInfoList;
  acfInfoList = convertToAcfInfoList(content); // 转换为AcfInfo对象列表
  return acfInfoList;
}

Future<List<WallpaperInfo>> getAllWallpaper(
  WidgetRef ref,
  String? folderPath,
) async {
  if (folderPath == null) return [];
  List<WallpaperInfo> wallpapers = [];
  Directory dir = Directory(folderPath);
  if (!(await dir.exists())) return [];
  final (
    dirList,
    acfInfoList,
  ) = await (Future.wait([dir.list().toList(), getAcfInfo()])).then(
    (results) =>
        (results[0] as List<FileSystemEntity>, results[1] as List<AcfInfo>),
  );
  DateTime? earliestDate;
  // 创建一个Map以便快速查找AcfInfo
  Map<String, AcfInfo> acfInfoMap = {};
  for (var acfInfo in acfInfoList) {
    acfInfoMap[acfInfo.id] = acfInfo;
  }
  for (FileSystemEntity folder in dirList) {
    if (folder is Directory) {
      String id = path.basename(folder.path);
      File file = File('${folder.path}\\project.json');
      if (await file.exists()) {
        String jsonString = await file.readAsString();
        final jsonMap = json.decode(jsonString);
        String title = jsonMap['title'];
        String? contentRating = jsonMap['contentrating'];
        if (contentRating == null) {
          debugPrint('没有分级: ${folder.path}');
          contentRating = '';
        }
        List<String> tags = List<String>.from(jsonMap['tags'] ?? []);
        String? type = jsonMap['type'];
        if (type == null) {
          debugPrint('没有类型: ${folder.path}');
          type = '';
        }
        String imgName = jsonMap['preview'];
        String previews = '${folder.path}\\$imgName';
        String? target = jsonMap['file'];
        if (target == null) {
          String temp = '${folder.path}\\directories\\customdirectory';
          target = await Directory(temp).exists() ? temp : '';
        } else {
          if (target.endsWith('json')) target = 'scene.pkg';
          if (target == '') debugPrint('空文件：${folder.path}');
          target = target == '' ? '' : '${folder.path}\\$target';
        }
        int size = 0;
        int? updateTime;
        final fileStat = await file.stat();
        DateTime createTime = fileStat.changed;
        if (earliestDate == null || createTime.isBefore(earliestDate)) {
          earliestDate = createTime;
        }
        if (acfInfoMap.containsKey(id)) {
          size = acfInfoMap[id]!.size;
          updateTime = acfInfoMap[id]!.time;
        } else {
          debugPrint('$id 没有获取到信息');
          size = await getSize(target);
          updateTime = null;
        }
        wallpapers.add(
          WallpaperInfo(
            id: id,
            title: title,
            contentRating: contentRating.toLowerCase(),
            tags: tags,
            previews: previews,
            type: type.toLowerCase(),
            updateTime: updateTime,
            createTime: createTime,
            target: target,
            size: size,
            folder: folder.path,
          ),
        );
      }
    }
  }
  if (earliestDate != null) {
    String earliestDateStr = earliestDate.toString().substring(0, 10);
    ref.read(earliestTimeProvider.notifier).update(earliestDateStr);
  }
  return wallpapers;
}

Future<void> refreshWallpaper(WidgetRef ref) async {
  ref.read(wallpaperListProvider.notifier).clear();
  List<WallpaperInfo> wallpapers = await getAllFile(ref);
  ref.read(wallpaperListProvider.notifier).addAll(wallpapers);
}
