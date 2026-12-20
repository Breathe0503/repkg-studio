import 'package:flutter/material.dart';
import 'package:repkg_studio/views/setting/setting.dart';
import 'package:repkg_studio/widgets/click_icon.dart';

class SettingBtn extends StatelessWidget {
  const SettingBtn({super.key});

  @override
  Widget build(BuildContext context) {
    return ClickIcon(
      width: 40,
      height: 32,
      icon: Icons.settings_outlined,
      onTap: () {
        showDialog(
          context: context,
          builder: (context) => SettingView(),
          barrierColor: Colors.black.withValues(alpha: .6),
        );
      },
    );
  }
}
