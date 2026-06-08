/// Sidebar — collapsible hierarchical tree view with search and graph toggle.

import 'package:flutter/material.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';

class WikiSidebar extends StatefulWidget {
  final PageTree? tree;
  final String? currentSlug;
  final void Function(String slug) onNavigate;
  final VoidCallback onSearch;
  final VoidCallback onToggleGraph;
  final bool showingGraph;

  /// Whether the sidebar is collapsed to icon-only width.
  final bool isCollapsed;

  /// Callback to toggle collapse state.
  final VoidCallback onToggleSidebar;

  const WikiSidebar({
    super.key,
    required this.tree,
    required this.currentSlug,
    required this.onNavigate,
    required this.onSearch,
    required this.onToggleGraph,
    required this.showingGraph,
    required this.isCollapsed,
    required this.onToggleSidebar,
  });

  @override
  State<WikiSidebar> createState() => _WikiSidebarState();
}

class _WikiSidebarState extends State<WikiSidebar> {
  // Track which directory nodes are expanded (default: all expanded)
  final Set<String> _expandedNodes = {'wiki'};

  @override
  void initState() {
    super.initState();
    // Auto-expand all top-level directories
    if (widget.tree != null) {
      for (final child in widget.tree!.children) {
        _expandedNodes.add(child.name);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = Theme.of(context).extension<UrsaColors>()!;

    return Container(
      decoration: BoxDecoration(
        color: c.backgroundSubtle,
        border: Border(
          right: BorderSide(color: c.borderSubtle, width: 1),
        ),
      ),
      child: Column(
        children: [
          // ── Header (adapts to collapsed/expanded) ──
          widget.isCollapsed
              ? _CollapsedHeader(
                  c: c,
                  showingGraph: widget.showingGraph,
                  onToggleGraph: widget.onToggleGraph,
                  onSearch: widget.onSearch,
                  onToggleSidebar: widget.onToggleSidebar,
                )
              : _ExpandedHeader(
                  c: c,
                  showingGraph: widget.showingGraph,
                  onToggleGraph: widget.onToggleGraph,
                  onSearch: widget.onSearch,
                  onToggleSidebar: widget.onToggleSidebar,
                ),

          // ── Tree (hidden when collapsed) ──
          if (!widget.isCollapsed)
            Expanded(
              child: widget.tree == null
                  ? const SizedBox()
                  : ListView(
                      padding: const EdgeInsets.symmetric(
                          vertical: 8, horizontal: 6),
                      children: _buildTreeNodes(
                          context, widget.tree!.children, '', c),
                    ),
            ),
        ],
      ),
    );
  }

  List<Widget> _buildTreeNodes(
    BuildContext context,
    List<PageTree> nodes,
    String parentKey,
    UrsaColors c,
  ) {
    final items = <Widget>[];
    for (final node in nodes) {
      if (node.children.isNotEmpty) {
        // Directory node — expandable
        final isExpanded =
            _expandedNodes.contains('$parentKey/${node.name}');
        items.add(
          _DirectoryNode(
            name: node.name,
            isExpanded: isExpanded,
            onToggle: () {
              setState(() {
                final key = '$parentKey/${node.name}';
                if (isExpanded) {
                  _expandedNodes.remove(key);
                } else {
                  _expandedNodes.add(key);
                }
              });
            },
            c: c,
          ),
        );
        if (isExpanded) {
          items.addAll(_buildTreeNodes(
            context,
            node.children,
            '$parentKey/${node.name}',
            c,
          ));
        }
      } else if (node.slug != null) {
        // Leaf node — page link
        final isActive = node.slug == widget.currentSlug;
        items.add(
          _PageNode(
            name: node.name,
            slug: node.slug!,
            isActive: isActive,
            onTap: () => widget.onNavigate(node.slug!),
            c: c,
          ),
        );
      }
    }
    return items;
  }
}

/// Header shown when sidebar is expanded.
class _ExpandedHeader extends StatelessWidget {
  final UrsaColors c;
  final bool showingGraph;
  final VoidCallback onToggleGraph;
  final VoidCallback onSearch;
  final VoidCallback onToggleSidebar;

  const _ExpandedHeader({
    required this.c,
    required this.showingGraph,
    required this.onToggleGraph,
    required this.onSearch,
    required this.onToggleSidebar,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.fromLTRB(14, 16, 10, 12),
      decoration: BoxDecoration(
        border: Border(
          bottom: BorderSide(color: c.borderSubtle, width: 1),
        ),
      ),
      child: Row(
        children: [
          // Logo
          Container(
            width: 28,
            height: 28,
            decoration: BoxDecoration(
              color: c.accent9,
              borderRadius: BorderRadius.circular(6),
            ),
            alignment: Alignment.center,
            child:
                const Icon(Icons.menu_book_rounded, size: 16, color: Colors.white),
          ),
          const SizedBox(width: 10),
          // Title
          Expanded(
            child: Text(
              'Wiki',
              style: UrsaTypography.titleSmall?.copyWith(
                color: c.textHighContrast,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
          // Graph toggle
          _IconButton(
            icon: showingGraph
                ? Icons.account_tree_rounded
                : Icons.share_rounded,
            isActive: showingGraph,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onToggleGraph,
            c: c,
          ),
          const SizedBox(width: 4),
          // Search button
          _IconButton(
            icon: Icons.search,
            isActive: false,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onSearch,
            c: c,
          ),
          const SizedBox(width: 4),
          // Collapse toggle
          _IconButton(
            icon: Icons.chevron_left,
            isActive: false,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onToggleSidebar,
            c: c,
          ),
        ],
      ),
    );
  }
}

/// Header shown when sidebar is collapsed — minimal icon-only layout.
class _CollapsedHeader extends StatelessWidget {
  final UrsaColors c;
  final bool showingGraph;
  final VoidCallback onToggleGraph;
  final VoidCallback onSearch;
  final VoidCallback onToggleSidebar;

  const _CollapsedHeader({
    required this.c,
    required this.showingGraph,
    required this.onToggleGraph,
    required this.onSearch,
    required this.onToggleSidebar,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: 12),
      decoration: BoxDecoration(
        border: Border(
          bottom: BorderSide(color: c.borderSubtle, width: 1),
        ),
      ),
      child: Column(
        children: [
          // Logo
          Container(
            width: 28,
            height: 28,
            decoration: BoxDecoration(
              color: c.accent9,
              borderRadius: BorderRadius.circular(6),
            ),
            alignment: Alignment.center,
            child:
                const Icon(Icons.menu_book_rounded, size: 16, color: Colors.white),
          ),
          const SizedBox(height: 10),
          // Graph toggle
          _IconButton(
            icon: Icons.account_tree_rounded,
            isActive: showingGraph,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onToggleGraph,
            c: c,
            compact: true,
          ),
          const SizedBox(height: 2),
          // Search button
          _IconButton(
            icon: Icons.search,
            isActive: false,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onSearch,
            c: c,
            compact: true,
          ),
          const SizedBox(height: 2),
          // Expand toggle
          _IconButton(
            icon: Icons.chevron_right,
            isActive: false,
            activeColor: c.accent9,
            defaultColor: c.textLowContrast,
            onTap: onToggleSidebar,
            c: c,
            compact: true,
          ),
        ],
      ),
    );
  }
}

/// Reusable icon button for sidebar actions.
class _IconButton extends StatelessWidget {
  final IconData icon;
  final bool isActive;
  final Color activeColor;
  final Color defaultColor;
  final VoidCallback onTap;
  final UrsaColors c;
  final bool compact;

  const _IconButton({
    required this.icon,
    required this.isActive,
    required this.activeColor,
    required this.defaultColor,
    required this.onTap,
    required this.c,
    this.compact = false,
  });

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Colors.transparent,
      child: InkWell(
        borderRadius: BorderRadius.circular(6),
        onTap: onTap,
        hoverColor: c.solidDefault.withValues(alpha: 0.3),
        child: Padding(
          padding: EdgeInsets.all(compact ? 6 : 4),
          child: Icon(
            icon,
            size: compact ? 18 : 18,
            color: isActive ? activeColor : defaultColor,
          ),
        ),
      ),
    );
  }
}

class _DirectoryNode extends StatelessWidget {
  final String name;
  final bool isExpanded;
  final VoidCallback onToggle;
  final UrsaColors c;

  const _DirectoryNode({
    required this.name,
    required this.isExpanded,
    required this.onToggle,
    required this.c,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 1),
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          borderRadius: BorderRadius.circular(6),
          onTap: onToggle,
          hoverColor: c.solidDefault.withValues(alpha: 0.2),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
            child: Row(
              children: [
                Icon(
                  isExpanded
                      ? Icons.keyboard_arrow_down
                      : Icons.keyboard_arrow_right,
                  size: 16,
                  color: c.textLowContrast,
                ),
                const SizedBox(width: 4),
                Icon(
                  isExpanded
                      ? Icons.folder_open_rounded
                      : Icons.folder_rounded,
                  size: 16,
                  color: c.accent9,
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    _capitalize(name),
                    style: UrsaTypography.labelSmall?.copyWith(
                      color: c.textLowContrast,
                      fontWeight: FontWeight.w500,
                      fontSize: 12,
                    ),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  String _capitalize(String s) {
    if (s.isEmpty) return s;
    return s[0].toUpperCase() + s.substring(1);
  }
}

class _PageNode extends StatelessWidget {
  final String name;
  final String slug;
  final bool isActive;
  final VoidCallback onTap;
  final UrsaColors c;

  const _PageNode({
    required this.name,
    required this.slug,
    required this.isActive,
    required this.onTap,
    required this.c,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 1),
      child: Material(
        color: isActive
            ? c.interactiveDefault.withValues(alpha: 0.5)
            : Colors.transparent,
        child: InkWell(
          borderRadius: BorderRadius.circular(6),
          onTap: onTap,
          hoverColor: c.solidDefault.withValues(alpha: 0.2),
          child: Padding(
            padding:
                const EdgeInsets.only(left: 32, right: 8, top: 5, bottom: 5),
            child: Row(
              children: [
                Icon(
                  Icons.description_outlined,
                  size: 14,
                  color: isActive ? c.accent9 : c.textLowContrast,
                ),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    _titleFromSlug(name),
                    style: UrsaTypography.labelSmall?.copyWith(
                      color: isActive ? c.accent9 : c.textLowContrast,
                      fontWeight: isActive ? FontWeight.w600 : FontWeight.w400,
                      fontSize: 12,
                    ),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  String _titleFromSlug(String name) {
    return name
        .replaceAll('-', ' ')
        .replaceAll('_', ' ')
        .split(' ')
        .map((w) => w.isEmpty ? '' : '${w[0].toUpperCase()}${w.substring(1)}')
        .join(' ');
  }
}
