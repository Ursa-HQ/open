import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wiki_models.dart';

/// HTTP client for the wiki-server API.
///
/// Configure [baseUrl] to point at the wiki-server instance.
/// Defaults to localhost:3501 for development.
class WikiApi {
  final String baseUrl;

  WikiApi({this.baseUrl = 'http://localhost:3501/wiki'});

  /// Fetch the sidebar tree.
  Future<PageTree> getIndex() async {
    final res = await http.get(Uri.parse('$baseUrl/index'));
    _check(res);
    return PageTree.fromJson(jsonDecode(res.body) as Map<String, dynamic>);
  }

  /// Fetch a single page by slug.
  Future<WikiPage> getPage(String slug) async {
    final res = await http.get(Uri.parse('$baseUrl/page/$slug'));
    _check(res);
    final data = jsonDecode(res.body) as Map<String, dynamic>;
    return WikiPage.fromJson(data['page'] as Map<String, dynamic>);
  }

  /// Fetch the full wiki graph.
  Future<WikiGraph> getGraph() async {
    final res = await http.get(Uri.parse('$baseUrl/graph'));
    _check(res);
    return WikiGraph.fromJson(jsonDecode(res.body) as Map<String, dynamic>);
  }

  /// Search pages by query.
  Future<List<WikiPage>> search(String query) async {
    final res =
        await http.get(Uri.parse('$baseUrl/search?q=${Uri.encodeQueryComponent(query)}'));
    _check(res);
    final data = jsonDecode(res.body) as Map<String, dynamic>;
    final results = data['results'] as List<dynamic>? ?? [];
    return results
        .map((e) => WikiPage.fromJson(e as Map<String, dynamic>))
        .toList();
  }

  void _check(http.Response res) {
    if (res.statusCode != 200) {
      throw HttpException(res.statusCode, res.body);
    }
  }
}

class HttpException implements Exception {
  final int statusCode;
  final String body;
  HttpException(this.statusCode, this.body);

  @override
  String toString() => 'HTTP $statusCode: $body';
}
