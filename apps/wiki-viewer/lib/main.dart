/// Wiki Viewer — standalone Flutter web SPA for browsing the internal wiki.
///
/// Uses [SeasonAwareApp] for seasonal dark theme, cross-frame season sync
/// (when loaded in the launcher iframe), path URL strategy, and error boundary.
/// Reads the URL path on load for deep-link support.

library;

import 'package:flutter/material.dart';
import 'package:ursahq_app_base/ursahq_app_base.dart';

import 'widgets/wiki_shell.dart';

void main() => runApp(const SeasonAwareApp(
  title: 'Wiki',
  home: WikiShell(),
));
