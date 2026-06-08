/// UrsaHQ Wiki Viewer — Main Entry Point
///
/// Standalone Flutter web SPA for browsing the internal wiki.
/// Connects to the wiki-server Axum API to render pages,
/// navigate the sidebar tree, search, and visualize the graph.
library;

import 'package:flutter/material.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import 'widgets/wiki_shell.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const WikiViewerApp());
}

class WikiViewerApp extends StatelessWidget {
  const WikiViewerApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Wiki',
      debugShowCheckedModeBanner: false,
      theme: UrsaTheme.dark(),
      darkTheme: UrsaTheme.dark(),
      themeMode: ThemeMode.dark,
      home: const WikiShell(),
    );
  }
}
