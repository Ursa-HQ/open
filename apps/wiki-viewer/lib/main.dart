/// UrsaHQ Wiki Viewer — Main Entry Point
///
/// Standalone Flutter web SPA for browsing the internal wiki.
/// Uses go_router for URL-based deep linking so paths like
/// /wiki/concepts/hermes-infra load the page directly.
library;

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import 'widgets/wiki_shell.dart';

final _router = GoRouter(
  initialLocation: '/',
  routes: [
    // Root — no page selected, show shell empty state
    GoRoute(
      path: '/',
      builder: (context, state) => const WikiShell(),
    ),
    // Single segment — /inbox, /home, etc.
    GoRoute(
      path: '/:slug',
      builder: (context, state) {
        final slug = state.pathParameters['slug'] ?? '';
        return WikiShell(initialSlug: slug);
      },
      // Multi-segment — /wiki/concepts/hermes-infra
      routes: [
        GoRoute(
          path: ':rest*',
          builder: (context, state) {
            final slug = state.pathParameters['slug'] ?? '';
            final rest = state.pathParameters['rest'] ?? '';
            return WikiShell(initialSlug: '$slug/$rest');
          },
        ),
      ],
    ),
  ],
);

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const WikiViewerApp());
}

class WikiViewerApp extends StatelessWidget {
  const WikiViewerApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title: 'Wiki',
      debugShowCheckedModeBanner: false,
      theme: UrsaTheme.dark(),
      darkTheme: UrsaTheme.dark(),
      themeMode: ThemeMode.dark,
      routerConfig: _router,
    );
  }
}
