import 'package:bot_toast/bot_toast.dart';
import 'package:easy_localization/easy_localization.dart';
import 'package:flutter/material.dart';
import 'package:local_notifier/local_notifier.dart';
import 'package:repkg_studio/constants/i10n.dart';
import 'package:repkg_studio/constants/keys.dart';
import 'package:repkg_studio/models/error.dart';
import 'package:repkg_studio/models/wallpaper.dart';
import 'package:repkg_studio/utils/storage.dart';
import 'package:repkg_studio/views/states/error.dart';
import 'package:repkg_studio/views/states/loading.dart';
import 'package:repkg_studio/widgets/toast.dart';

void showSelectFolderToast(String message) {
  BotToast.showCustomText(
    duration: Duration(seconds: 5),
    toastBuilder: (void Function() cancelFunc) {
      return ToastView(
        icon: Icons.lightbulb_circle_rounded,
        iconColor: Colors.blue,
        text: message,
      );
    },
  );
}

void showCopyToast() {
  BotToast.showCustomText(
    duration: Duration(seconds: 3),
    toastBuilder: (void Function() cancelFunc) {
      return ToastView(
        icon: Icons.check_circle,
        iconColor: Colors.green,
        text: tr(AppI10n.dialogCopySuccess),
      );
    },
  );
}

void showProjectToast(List<String> list) {
  int length = list.length;
  String text = length > 0
      ? tr(
          AppI10n.dialogExtractProject,
          namedArgs: {'count': length.toString()},
        )
      : tr(AppI10n.dialogOperationCompleted);
  int index = StorageUtil.getInt(AppKeys.notificationType) ?? 1;
  if (index == 1) {
    BotToast.showCustomText(
      duration: Duration(seconds: 5),
      toastBuilder: (void Function() cancelFunc) {
        return ToastView(
          icon: Icons.check_circle,
          iconColor: Colors.green,
          text: text,
        );
      },
    );
    return;
  }
  LocalNotification notification = LocalNotification(title: text);
  notification.show();
}

void showExtractSuccessToast() {
  int index = StorageUtil.getInt(AppKeys.notificationType) ?? 1;
  if (index == 1) {
    BotToast.showCustomText(
      duration: Duration(seconds: 3),
      toastBuilder: (void Function() cancelFunc) {
        return ToastView(
          icon: Icons.check_circle,
          iconColor: Colors.green,
          text: tr(AppI10n.dialogOperationCompleted),
        );
      },
    );
    return;
  }
  LocalNotification notification = LocalNotification(
    title: tr(AppI10n.dialogOperationCompleted),
  );
  notification.show();
}

void projectNoExistToast(String folder) {
  BotToast.showCustomText(
    duration: Duration(seconds: 5),
    toastBuilder: (void Function() cancelFunc) {
      return ToastView(
        icon: Icons.warning_rounded,
        iconColor: Colors.red,
        text: tr(AppI10n.projectNoExist),
      );
    },
  );
}

void showErrorToast(String message) {
  BotToast.showCustomText(
    duration: Duration(seconds: 5),
    toastBuilder: (void Function() cancelFunc) {
      return ToastView(
        icon: Icons.warning_rounded,
        iconColor: Colors.red,
        text: message,
      );
    },
  );
}

CancelFunc showLoadingView(List<WallpaperInfo> list) {
  return BotToast.showCustomLoading(
    backgroundColor: Colors.black.withValues(alpha: .6),
    toastBuilder: (void Function() cancelFunc) => LoadingView(list),
  );
}

void showErrorView(List<ErrorInfo> errList) {
  BotToast.showCustomLoading(
    backgroundColor: Colors.black.withValues(alpha: .6),
    toastBuilder: (void Function() cancelFunc) =>
        ErrorView(errList, cancelFunc),
  );
}
