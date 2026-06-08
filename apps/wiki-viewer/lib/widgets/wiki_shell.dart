/// Main wiki shell — collapsible sidebar on the left, content pane on the right.
/// Uses go_router for URL-based deep linking.

import 'dart:html' show window;

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';
import '../services/wiki_api.dart';
import 'wiki_sidebar.dart';
import 'wiki_page_viewer.dart';
import 'wiki_search.dart';
import 'wiki_graph_view.dart';

/// Navigation mode for the content area.
enum WikiView { page, graph }

/// Width constants matching the design system sidebar conventions.
abstract final class SidebarWidth {
  SidebarWidth._();
  static const double expanded = 240;
  static const double collapsed = 56;
}

/// The main shell — collapsible sidebar + content area.
class WikiShell extends StatefulWidget {
  /// When provided from go_router, loads this page on init.
  final String? initialSlug;

  const WikiShell({super.key, this.initialSlug});

  @override
  State<WikiShell> createState() => _WikiShellState();
}

class _WikiShellState extends State<WikiShell> {
  final WikiApi _api = WikiApi(
    baseUrl: const String.fromEnvironment(
      'WIKI_API_URL',
      defaultValue: 'http://192.168.0.23:3501/wiki',
    ),
  );

  PageTree? _tree;
  WikiPage? _currentPage;
  WikiGraph? _graph;
  WikiView _currentView = WikiView.page;
  bool _loading = true;
  String? _error;

  /// Whether the sidebar is collapsed (icon-only mode).
  bool _isSidebarCollapsed = false;

  @override
  void initState() {
    super.initState();
    // Restore sidebar state from localStorage
    _isSidebarCollapsed =
        window.localStorage['wiki_sidebar_collapsed'] == 'true';
    _loadIndex();
  }

  double get _sidebarWidth =>
      _isSidebarCollapsed ? SidebarWidth.collapsed : SidebarWidth.expanded;

  /// Load the index (tree + graph), then optionally the initial page.
  Future<void> _loadIndex() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      // Load tree and graph in parallel
      final results = await Future.wait([
        _api.getIndex(),
        _api.getGraph(),
        // If we have an initial slug, load that page too
        if (widget.initialSlug != null && widget.initialSlug!.isNotEmpty)
          _api.getPage(widget.initialSlug!),
      ]);

      final tree = results[0] as PageTree;
      final graph = results[1] as WikiGraph;
      WikiPage? initialPage;
      if (results.length > 2) {
        initialPage = results[2] as WikiPage;
      }

      if (!mounted) return;
      setState(() {
        _tree = tree;
        _graph = graph;
        _currentPage = initialPage;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  /// Navigate to a page by slug — updates URL and loads content.
  Future<void> _navigateToPage(String slug) async {
    // Update browser URL via go_router
    context.go('/$slug');

    setState(() => _loading = true);
    try {
      final page = await _api.getPage(slug);
      if (!mounted) return;
      setState(() {
        _currentPage = page;
        _currentView = WikiView.page;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  /// Toggle sidebar between expanded and collapsed.
  void _toggleSidebar() {
    setState(() {
      _isSidebarCollapsed = !_isSidebarCollapsed;
    });
    window.localStorage['wiki_sidebar_collapsed'] =
        _isSidebarCollapsed.toString();
  }

  /// Show the search delegate.
  void _showSearch() {
    showSearch(
      context: context,
      delegate: WikiSearchDelegate(api: _api),
    ).then((slug) {
      if (slug != null) {
        _navigateToPage(slug);
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final c = Theme.of(context).extension<UrsaColors>()!;

    // Full-screen loading state (first load only)
    if (_loading && _tree == null) {
      return Scaffold(
        backgroundColor: c.backgroundCanvas,
        body: Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              SizedBox(
                width: 28,
                height: 28,
                child: CircularProgressIndicator(
                  strokeWidth: 2,
                  color: c.accent9,
                ),
              ),
              const SizedBox(height: 12),
              Text(
                'Loading wiki…',
                style: TextStyle(color: c.textLowContrast),
              ),
            ],
          ),
        ),
      );
    }

    // Error state (no tree loaded)
    if (_error != null && _tree == null) {
      return Scaffold(
        backgroundColor: c.backgroundCanvas,
        body: Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.cloud_off, size: 48, color: c.textLowContrast),
              const SizedBox(height: 12),
              Text(
                'Could not load wiki',
                style: TextStyle(
                  color: c.textHighContrast,
                  fontSize: 18,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(height: 8),
              Text(
                _error!,
                style: TextStyle(color: c.textLowContrast, fontSize: 12),
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 16),
              UrsaSoftButton(
                label: 'Retry',
                onTap: _loadIndex,
              ),
            ],
          ),
        ),
      );
    }

    return Scaffold(
      backgroundColor: c.backgroundCanvas,
      body: Row(
        children: [
          // ── Sidebar (animated width) ──
          AnimatedContainer(
            duration: const Duration(milliseconds: 200),
            curve: Curves.easeInOut,
            width: _sidebarWidth,
            child: WikiSidebar(
              tree: _tree,
              currentSlug: _currentPage?.slug,
              onNavigate: _navigateToPage,
              onSearch: _showSearch,
              onToggleGraph: () {
                setState(() {
                  _currentView = _currentView == WikiView.graph
                      ? WikiView.page
                      : WikiView.graph;
                });
              },
              showingGraph: _currentView == WikiView.graph,
              isCollapsed: _isSidebarCollapsed,
              onToggleSidebar: _toggleSidebar,
            ),
          ),

          // ── Content Area ──
          Expanded(
            child: _buildContent(c),
          ),
        ],
      ),
    );
  }

  Widget _buildContent(UrsaColors c) {
    // Secondary loading state (page navigation within loaded wiki)
    if (_loading) {
      return Center(
        child: SizedBox(
          width: 24,
          height: 24,
          child: CircularProgressIndicator(
            strokeWidth: 2,
            color: c.accent9,
          ),
        ),
      );
    }

    // Graph view
    if (_currentView == WikiView.graph && _graph != null) {
      return WikiGraphView(
        graph: _graph!,
        onNodeTap: (slug) => _navigateToPage(slug),
        api: _api,
        c: c,
      );
    }

    // No page selected yet
    if (_currentPage == null) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 48,
              height: 48,
              decoration: BoxDecoration(
                color: c.accent9.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(12),
              ),
              alignment: Alignment.center,
              child: Icon(Icons.menu_book_rounded, color: c.accent9, size: 24),
            ),
            const SizedBox(height: 16),
            Text(
              'Select a page from the sidebar',
              style: TextStyle(color: c.textLowContrast),
            ),
          ],
        ),
      );
    }

    // Render the page
    return WikiPageViewer(
      page: _currentPage!,
      onNavigate: _navigateToPage,
      c: c,
    );
  }
}
