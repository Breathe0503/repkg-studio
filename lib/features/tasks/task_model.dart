enum TaskStatus { queued, running, completed, failed, cancelled }

enum ExtractTaskMode { wallpaper, project, entries }

class ExtractTaskItem {
  final String id;
  final String title;
  final String sourcePath;
  final String outputDir;
  final ExtractTaskMode mode;
  final bool overwrite;
  final bool excludeTexture;
  final List<String> entryPaths;
  final bool singleDir;
  final bool noTexConvert;
  final TaskStatus status;
  final String? errorMessage;
  final int extractedFiles;
  final int convertedTextures;
  final int skippedFiles;
  final DateTime createdAt;
  final DateTime? startedAt;
  final DateTime? finishedAt;

  const ExtractTaskItem({
    required this.id,
    required this.title,
    required this.sourcePath,
    required this.outputDir,
    required this.mode,
    this.overwrite = false,
    this.excludeTexture = false,
    this.entryPaths = const [],
    this.singleDir = false,
    this.noTexConvert = false,
    this.status = TaskStatus.queued,
    this.errorMessage,
    this.extractedFiles = 0,
    this.convertedTextures = 0,
    this.skippedFiles = 0,
    required this.createdAt,
    this.startedAt,
    this.finishedAt,
  });

  ExtractTaskItem copyWith({
    TaskStatus? status,
    String? errorMessage,
    bool clearError = false,
    int? extractedFiles,
    int? convertedTextures,
    int? skippedFiles,
    DateTime? startedAt,
    DateTime? finishedAt,
  }) {
    return ExtractTaskItem(
      id: id,
      title: title,
      sourcePath: sourcePath,
      outputDir: outputDir,
      mode: mode,
      overwrite: overwrite,
      excludeTexture: excludeTexture,
      entryPaths: entryPaths,
      singleDir: singleDir,
      noTexConvert: noTexConvert,
      status: status ?? this.status,
      errorMessage: clearError ? null : (errorMessage ?? this.errorMessage),
      extractedFiles: extractedFiles ?? this.extractedFiles,
      convertedTextures: convertedTextures ?? this.convertedTextures,
      skippedFiles: skippedFiles ?? this.skippedFiles,
      createdAt: createdAt,
      startedAt: startedAt ?? this.startedAt,
      finishedAt: finishedAt ?? this.finishedAt,
    );
  }

  Duration? get duration {
    if (startedAt == null) return null;
    final end = finishedAt ?? DateTime.now();
    return end.difference(startedAt!);
  }
}

class TaskQueueState {
  final List<ExtractTaskItem> tasks;
  final int maxConcurrency;

  const TaskQueueState({this.tasks = const [], this.maxConcurrency = 4});

  int get queuedCount =>
      tasks.where((t) => t.status == TaskStatus.queued).length;
  int get runningCount =>
      tasks.where((t) => t.status == TaskStatus.running).length;
  int get completedCount =>
      tasks.where((t) => t.status == TaskStatus.completed).length;
  int get failedCount =>
      tasks.where((t) => t.status == TaskStatus.failed).length;
  int get activeCount => queuedCount + runningCount;

  TaskQueueState copyWith({
    List<ExtractTaskItem>? tasks,
    int? maxConcurrency,
  }) {
    return TaskQueueState(
      tasks: tasks ?? this.tasks,
      maxConcurrency: maxConcurrency ?? this.maxConcurrency,
    );
  }
}
