/// Main wiki shell — sidebar tree on the left, content pane on the right.

import 'package:flutter/material.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';
import '../services/wiki_api.dart';
import 'wiki_sidebar.dart';
import 'wiki_page_viewer.dart';
import 'wiki_search.dart';
import 'wiki_graph_view.dart';

/// Navigation mode for the content area.
enum WikiView { page, graph }

/// The main shell — sidebar + content area.
class WikiShell extends StatefulWidget {
  const WikiShell({super.key});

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

  @override
  void initState() {
    super.initState();
    _loadIndex();
  }

  Future<void> _loadIndex() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final tree = await _api.getIndex();
      final graph = await _api.getGraph();
      if (!mounted) return;
      setState(() {
        _tree = tree;
        _graph = graph;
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

  Future<void> _navigateToPage(String slug) async {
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
          // ── Sidebar ──
          WikiSidebar(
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

    // If no page selected and in graph view, show graph
    if (_currentView == WikiView.graph && _graph != null) {
      return WikiGraphView(
        graph: _graph!,
        onNodeTap: (slug) => _navigateToPage(slug),
        api: _api,
        c: c,
      );
    }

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

    return WikiPageViewer(
      page: _currentPage!,
      onNavigate: _navigateToPage,
      c: c,
    );
  }
}
