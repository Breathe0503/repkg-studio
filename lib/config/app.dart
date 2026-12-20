import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:local_notifier/local_notifier.dart';
import 'package:repkg_studio/constants/keys.dart';
import 'package:repkg_studio/constants/strings.dart';
import 'package:repkg_studio/src/rust/frb_generated.dart';
import 'package:repkg_studio/utils/pack.dart';
import 'package:repkg_studio/utils/storage.dart';
import 'package:window_manager/window_manager.dart';

class AppConfig {
  static Future<void> init(List<String> args) async {
    WidgetsFlutterBinding.ensureInitialized();
    await RustLib.init();
    await PackInfo.init();
    await StorageUtil.init();
    await EasyLocalization.ensureInitialized();
    await windowManager.ensureInitialized();

    // TODO: 注释
    // await StorageUtil.clear();

    await localNotifier.setup(
      appName: AppStrings.appName,
      shortcutPolicy: ShortcutPolicy.requireCreate,
    );

    WindowOptions windowOptions = WindowOptions(
      size: Size(1060, 720),
      minimumSize: Size(1060, 720),
      center: true,
      title: AppStrings.appName,
      backgroundColor: Colors.transparent,
      titleBarStyle: TitleBarStyle.hidden,
    );
    windowManager.waitUntilReadyToShow(windowOptions, () async {
      if (StorageUtil.getBool(AppKeys.maximizeOpen)) {
        windowManager.maximize();
      }
      await windowManager.show();
      await windowManager.focus();
      await windowManager.setAsFrameless();
      await windowManager.setHasShadow(true);
    });
  }
}
