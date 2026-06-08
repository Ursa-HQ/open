/// Graph visualization — force-directed layout rendered via CustomPainter.

import 'dart:math';

import 'package:flutter/material.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';
import '../services/wiki_api.dart';

class WikiGraphView extends StatefulWidget {
  final WikiGraph graph;
  final void Function(String slug) onNodeTap;
  final WikiApi api;
  final UrsaColors c;

  const WikiGraphView({
    super.key,
    required this.graph,
    required this.onNodeTap,
    required this.api,
    required this.c,
  });

  @override
  State<WikiGraphView> createState() => _WikiGraphViewState();
}

class _WikiGraphViewState extends State<WikiGraphView>
    with SingleTickerProviderStateMixin {
  late Map<String, Offset> _positions;
  String? _hoveredNode;
  String? _selectedNode;
  WikiPage? _selectedPage;
  bool _loadingPage = false;

  // Force simulation params
  final double _repulsion = 8000;
  final double _attraction = 0.005;
  final double _centerGravity = 0.01;

  @override
  void initState() {
    super.initState();
    _positions = _initialPositions();
    _simulate();
  }

  Map<String, Offset> _initialPositions() {
    final rng = Random(42);
    final positions = <String, Offset>{};
    final center = const Offset(400, 300);
    for (final node in widget.graph.nodes) {
      positions[node.id] = Offset(
        center.dx + (rng.nextDouble() - 0.5) * 600,
        center.dy + (rng.nextDouble() - 0.5) * 400,
      );
    }
    return positions;
  }

  void _simulate() {
    final nodes = widget.graph.nodes;
    final edges = widget.graph.edges;

    // Iterate force simulation
    for (int iter = 0; iter < 100; iter++) {
      // Repulsion between all pairs
      final forces = <String, Offset>{};
      for (final node in nodes) {
        forces[node.id] = Offset.zero;
      }

      for (int i = 0; i < nodes.length; i++) {
        for (int j = i + 1; j < nodes.length; j++) {
          final a = nodes[i].id;
          final b = nodes[j].id;
          final posA = _positions[a]!;
          final posB = _positions[b]!;
          final dx = posA.dx - posB.dx;
          final dy = posA.dy - posB.dy;
          final dist = max(sqrt(dx * dx + dy * dy), 1.0);
          final force = _repulsion / (dist * dist);
          final fx = force * dx / dist;
          final fy = force * dy / dist;
          forces[a] = forces[a]! + Offset(fx, fy);
          forces[b] = forces[b]! + Offset(-fx, -fy);
        }
      }

      // Attraction along edges
      for (final edge in edges) {
        final source = _positions[edge.source];
        final target = _positions[edge.target];
        if (source == null || target == null) continue;
        final dx = target.dx - source.dx;
        final dy = target.dy - source.dy;
        final dist = max(sqrt(dx * dx + dy * dy), 1.0);
        final force = _attraction * dist;
        forces[edge.source] =
            forces[edge.source]! + Offset(force * dx / dist, force * dy / dist);
        forces[edge.target] =
            forces[edge.target]! + Offset(-force * dx / dist, -force * dy / dist);
      }

      // Center gravity
      final center = const Offset(400, 300);
      for (final node in nodes) {
        final pos = _positions[node.id]!;
        final dx = center.dx - pos.dx;
        final dy = center.dy - pos.dy;
        forces[node.id] =
            forces[node.id]! + Offset(dx * _centerGravity, dy * _centerGravity);
      }

      // Apply forces
      for (final node in nodes) {
        final f = forces[node.id]!;
        final p = _positions[node.id]!;
        _positions[node.id] = Offset(
          p.dx + f.dx,
          p.dy + f.dy,
        );
      }
    }
  }

  Future<void> _selectNode(String slug) async {
    setState(() {
      _selectedNode = slug;
      _loadingPage = true;
    });
    try {
      final page = await widget.api.getPage(slug);
      if (!mounted) return;
      setState(() {
        _selectedPage = page;
        _loadingPage = false;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() => _loadingPage = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        // ── Graph Canvas ──
        Expanded(
          flex: 3,
          child: MouseRegion(
            onHover: (event) {
              // Check which node is under the cursor
              final pos = event.localPosition;
              String? found;
              for (final node in widget.graph.nodes) {
                final p = _positions[node.id];
                if (p == null) continue;
                if ((pos - p).distance < 24) {
                  found = node.id;
                  break;
                }
              }
              if (found != _hoveredNode) {
                setState(() => _hoveredNode = found);
              }
            },
            child: GestureDetector(
              onTapUp: (details) {
                final pos = details.localPosition;
                for (final node in widget.graph.nodes) {
                  final p = _positions[node.id];
                  if (p == null) continue;
                  if ((pos - p).distance < 24) {
                    _selectNode(node.id);
                    return;
                  }
                }
              },
              child: CustomPaint(
                painter: _GraphPainter(
                  graph: widget.graph,
                  positions: _positions,
                  hoveredNode: _hoveredNode,
                  selectedNode: _selectedNode,
                  c: widget.c,
                ),
                size: const Size(double.infinity, double.infinity),
              ),
            ),
          ),
        ),

        // ── Selected Node Info Panel ──
        if (_selectedNode != null)
          Container(
            width: 280,
            decoration: BoxDecoration(
              color: widget.c.backgroundSubtle,
              border: Border(
                left: BorderSide(color: widget.c.borderSubtle, width: 1),
              ),
            ),
            child: _buildInfoPanel(),
          ),
      ],
    );
  }

  Widget _buildInfoPanel() {
    if (_loadingPage) {
      return const Center(child: CircularProgressIndicator());
    }

    if (_selectedPage == null) {
      // Show just the node name
      final node = widget.graph.nodes.firstWhere(
        (n) => n.id == _selectedNode,
        orElse: () => GraphNode(id: _selectedNode!, title: _selectedNode!, tags: []),
      );
      return Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(node.title, style: const TextStyle(fontWeight: FontWeight.w600)),
            const SizedBox(height: 8),
            UrsaSoftButton(
                label: 'Open page',
                onTap: () => widget.onNodeTap(node.id),
              ),
          ],
        ),
      );
    }

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            _selectedPage!.title,
            style: TextStyle(
              color: widget.c.textHighContrast,
              fontSize: 18,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 8),
          if (_selectedPage!.tags.isNotEmpty)
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: _selectedPage!.tags.map((tag) {
                return Container(
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(
                    color: widget.c.accent9.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(4),
                  ),
                  child: Text(tag,
                      style: TextStyle(
                          color: widget.c.accent11, fontSize: 11)),
                );
              }).toList(),
            ),
          const SizedBox(height: 12),
          Text(
            'Links to: ${_selectedPage!.links.length} pages',
            style: TextStyle(color: widget.c.textLowContrast, fontSize: 12),
          ),
          Text(
            'Linked from: ${_selectedPage!.backlinks.length} pages',
            style: TextStyle(color: widget.c.textLowContrast, fontSize: 12),
          ),
          const Spacer(),
          SizedBox(
            width: double.infinity,
            child: UrsaSoftButton(
              label: 'Open page →',
              onTap: () => widget.onNodeTap(_selectedPage!.slug),
            ),
          ),
        ],
      ),
    );
  }
}

class _GraphPainter extends CustomPainter {
  final WikiGraph graph;
  final Map<String, Offset> positions;
  final String? hoveredNode;
  final String? selectedNode;
  final UrsaColors c;

  _GraphPainter({
    required this.graph,
    required this.positions,
    required this.hoveredNode,
    required this.selectedNode,
    required this.c,
  });

  @override
  void paint(Canvas canvas, Size size) {
    // Draw edges
    for (final edge in graph.edges) {
      final source = positions[edge.source];
      final target = positions[edge.target];
      if (source == null || target == null) continue;

      final isHighlighted =
          (hoveredNode == edge.source || hoveredNode == edge.target) ||
          (selectedNode == edge.source || selectedNode == edge.target);

      canvas.drawLine(
        source,
        target,
        Paint()
          ..color = isHighlighted
              ? c.accent9.withValues(alpha: 0.6)
              : c.borderSubtle.withValues(alpha: 0.4)
          ..strokeWidth = isHighlighted ? 2 : 1,
      );
    }

    // Draw nodes
    for (final node in graph.nodes) {
      final pos = positions[node.id];
      if (pos == null) continue;

      final isHovered = node.id == hoveredNode;
      final isSelected = node.id == selectedNode;
      final radius = isSelected ? 14.0 : (isHovered ? 12.0 : 8.0);
      final linkCount = graph.edges
          .where((e) => e.source == node.id || e.target == node.id)
          .length;

      // Node circle
      canvas.drawCircle(
        pos,
        radius,
        Paint()
          ..color = isSelected
              ? c.accent9
              : isHovered
                  ? c.accent9.withValues(alpha: 0.8)
                  : c.accent9.withValues(alpha: 0.4 + min(1.0, linkCount / 10) * 0.4)
          ..style = PaintingStyle.fill,
      );

      // Node border on hover
      if (isHovered || isSelected) {
        canvas.drawCircle(
          pos,
          radius + 2,
          Paint()
            ..color = c.accent9.withValues(alpha: 0.3)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 2,
        );
      }

      // Label for selected/hovered nodes
      if (isHovered || isSelected) {
        final textPainter = TextPainter(
          text: TextSpan(
            text: node.title,
            style: TextStyle(
              color: c.textHighContrast,
              fontSize: 11,
              fontWeight: FontWeight.w500,
            ),
          ),
          textDirection: TextDirection.ltr,
        );
        textPainter.layout();
        textPainter.paint(canvas, Offset(pos.dx - textPainter.width / 2, pos.dy + radius + 6));
      }
    }
  }

  @override
  bool shouldRepaint(covariant _GraphPainter oldDelegate) => true;
}
