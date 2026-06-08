/// Data models for the wiki API responses.

/// A single wiki page with rendered HTML content.
class WikiPage {
  final String slug;
  final String title;
  final List<String> tags;
  final String? created;
  final String bodyHtml;
  final List<String> links;
  final List<String> backlinks;

  WikiPage({
    required this.slug,
    required this.title,
    required this.tags,
    this.created,
    required this.bodyHtml,
    required this.links,
    required this.backlinks,
  });

  factory WikiPage.fromJson(Map<String, dynamic> json) {
    return WikiPage(
      slug: json['slug'] as String? ?? '',
      title: json['title'] as String? ?? 'Untitled',
      tags: (json['tags'] as List<dynamic>?)
              ?.map((e) => e.toString())
              .toList() ??
          [],
      created: json['created'] as String?,
      bodyHtml: json['body_html'] as String? ?? '',
      links:
          (json['links'] as List<dynamic>?)?.map((e) => e.toString()).toList() ??
              [],
      backlinks:
          (json['backlinks'] as List<dynamic>?)
              ?.map((e) => e.toString())
              .toList() ??
          [],
    );
  }
}

/// A node in the hierarchical sidebar tree.
class PageTree {
  final String name;
  final String? slug;
  final List<PageTree> children;

  PageTree({
    required this.name,
    this.slug,
    required this.children,
  });

  factory PageTree.fromJson(Map<String, dynamic> json) {
    return PageTree(
      name: json['name'] as String? ?? '',
      slug: json['slug'] as String?,
      children: (json['children'] as List<dynamic>?)
              ?.map((e) => PageTree.fromJson(e as Map<String, dynamic>))
              .toList() ??
          [],
    );
  }
}

/// A graph node for visualization.
class GraphNode {
  final String id;
  final String title;
  final List<String> tags;

  GraphNode({
    required this.id,
    required this.title,
    required this.tags,
  });

  factory GraphNode.fromJson(Map<String, dynamic> json) {
    return GraphNode(
      id: json['id'] as String? ?? '',
      title: json['title'] as String? ?? '',
      tags: (json['tags'] as List<dynamic>?)
              ?.map((e) => e.toString())
              .toList() ??
          [],
    );
  }
}

/// An edge connecting two graph nodes.
class GraphEdge {
  final String source;
  final String target;

  GraphEdge({required this.source, required this.target});

  factory GraphEdge.fromJson(Map<String, dynamic> json) {
    return GraphEdge(
      source: json['source'] as String? ?? '',
      target: json['target'] as String? ?? '',
    );
  }
}

/// The full wiki graph.
class WikiGraph {
  final List<GraphNode> nodes;
  final List<GraphEdge> edges;

  WikiGraph({required this.nodes, required this.edges});

  factory WikiGraph.fromJson(Map<String, dynamic> json) {
    return WikiGraph(
      nodes: (json['nodes'] as List<dynamic>?)
              ?.map((e) => GraphNode.fromJson(e as Map<String, dynamic>))
              .toList() ??
          [],
      edges: (json['edges'] as List<dynamic>?)
              ?.map((e) => GraphEdge.fromJson(e as Map<String, dynamic>))
              .toList() ??
          [],
    );
  }
}
