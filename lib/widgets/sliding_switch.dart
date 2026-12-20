import 'package:flutter/material.dart';
import 'package:repkg_studio/config/custom_theme.dart';

class SlidingSwitch extends StatelessWidget {
  const SlidingSwitch({
    super.key,
    required this.initialValue,
    required this.children,
    required this.onValueChanged,
  });

  final int initialValue;
  final Map<int, Widget> children;
  final void Function(int) onValueChanged;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final segTheme = theme.extension<SlidingSegmentedTheme>();
    final bgColor =
        segTheme?.backgroundColor ?? theme.colorScheme.surfaceContainerHighest;
    final thumbColor =
        segTheme?.foregroundColor ?? theme.colorScheme.surface;
    final selectedKey = initialValue + 1;

    return Container(
      height: 34,
      padding: const EdgeInsets.all(3),
      decoration: BoxDecoration(
        color: bgColor,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: children.entries.map((entry) {
          final isSelected = entry.key == selectedKey;
          return MouseRegion(
            cursor: SystemMouseCursors.click,
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: () {
                if (!isSelected) {
                  onValueChanged(entry.key);
                }
              },
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 180),
                curve: Curves.easeOut,
                padding: const EdgeInsets.symmetric(horizontal: 12),
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: isSelected ? thumbColor : Colors.transparent,
                  borderRadius: BorderRadius.circular(6),
                  boxShadow: isSelected
                      ? [
                          BoxShadow(
                            color: Colors.black.withValues(alpha: 0.08),
                            blurRadius: 3,
                            offset: const Offset(0, 1),
                          ),
                        ]
                      : null,
                ),
                child: entry.value,
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}
