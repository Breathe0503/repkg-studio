import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/views/setting/setting_about_group.dart';
import 'package:repkg_studio/views/setting/setting_config_group.dart';
import 'package:repkg_studio/views/setting/setting_filter_group.dart';
import 'package:repkg_studio/views/setting/setting_system_group.dart';
import 'package:repkg_studio/widgets/dialog.dart';

class SettingPanelView extends StatelessWidget {
  const SettingPanelView({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Material(
      type: MaterialType.transparency,
      child: Align(
        alignment: Alignment.topCenter,
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 760),
          child: SingleChildScrollView(
            padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  tr(AppI10n.settingTitle),
                  style: theme.textTheme.headlineSmall?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: 12),
                SettingFilterGroup(),
                SettingConfigGroup(),
                SettingSystemGroup(),
                SettingAboutGroup(),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class SettingView extends StatelessWidget {
  const SettingView({super.key});

  @override
  Widget build(BuildContext context) {
    return DialogView(
      title: tr(AppI10n.settingTitle),
      content: SingleChildScrollView(
        padding: EdgeInsets.only(left: 24, right: 16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            SettingFilterGroup(),
            SettingConfigGroup(),
            SettingSystemGroup(),
            SettingAboutGroup(),
          ],
        ),
      ),
      onClose: () => Navigator.of(context).pop(),
    );
  }
}
