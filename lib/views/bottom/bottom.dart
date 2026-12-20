import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/cores/base.dart';
import 'package:repkg_studio/cores/extract.dart';
import 'package:repkg_studio/models/wallpaper.dart';
import 'package:repkg_studio/provider/system.dart';
import 'package:repkg_studio/provider/wallpaper.dart';
import 'package:repkg_studio/views/bottom/toggle_input.dart';
import 'package:repkg_studio/widgets/custom_btn.dart';

import 'function_selected_btn.dart';

class BottomView extends ConsumerWidget {
  const BottomView({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    List<WallpaperInfo> checkedList = ref.watch(checkedWallpaperListProvider);
    return Container(
      height: 48,
      padding: EdgeInsets.symmetric(horizontal: 16),
      child: Row(
        spacing: 8,
        children: [
          FunctionSelectedBtn(),
          ToggleInput(),
          CustomBtn(
            onPressed: ref.watch(exportPathProvider) == null
                ? null
                : () async => await browseFolder(ref),
            label: tr(AppI10n.homeBrowseFolder),
          ),
          if (checkedList.isEmpty)
            CustomBtn(
              onPressed: () => extractAll(ref),
              label: tr(AppI10n.homeExtractAll),
            ),
          if (checkedList.isNotEmpty) ...[
            CustomBtn(
              onPressed: () => extractChecked(ref),
              label: tr(AppI10n.homeExtractChecked),
            ),
            CustomBtn(
              onPressed: () => clearChecked(ref),
              label: tr(AppI10n.homeCancelChecked),
            ),
            CustomBtn(
              onPressed: () => deleteChecked(ref),
              label: tr(AppI10n.homeDeleteChecked),
              backgroundColor: Colors.red,
            ),
          ],
        ],
      ),
    );
  }
}
