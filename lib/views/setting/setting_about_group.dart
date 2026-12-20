import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/constants/strings.dart';
import 'package:repkg_studio/src/rust/api/repkg.dart';
import 'package:repkg_studio/utils/pack.dart';
import 'package:repkg_studio/widgets/link_text.dart';
import 'package:repkg_studio/widgets/setting_info.dart';
import 'package:repkg_studio/widgets/setting_label.dart';

class SettingAboutGroup extends ConsumerWidget {
  const SettingAboutGroup({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SettingLabel(tr(AppI10n.settingAboutLabel)),
        SizedBox(height: 8),
        SettingInfo(
          title: tr(AppI10n.settingAboutOpenSourceLicense),
          content: AppStrings.license,
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutRepkgVersion),
          content: repkgVersion(),
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutRepkgAuthor),
          content: AppStrings.repkgAuthor,
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutRepkgUrl),
          child: LinkText(
            label: AppStrings.repkgRepo,
            uri: AppStrings.repkgRepo,
          ),
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutWeRepkgVersion),
          content: PackInfo.getVersion(),
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutWeRepkgAuthor),
          content: AppStrings.appAuthor,
        ),
        SettingInfo(
          title: tr(AppI10n.settingAboutWeRepkgUrl),
          child: Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                LinkText(
                  label: AppStrings.appRepoGithub,
                  uri: AppStrings.appRepoGithub,
                ),
                LinkText(
                  label: AppStrings.appRepoGitte,
                  uri: AppStrings.appRepoGitte,
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}
