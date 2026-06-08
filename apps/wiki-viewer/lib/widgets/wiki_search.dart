/// Search delegate — full-text search across all wiki pages.

import 'package:flutter/material.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';
import '../services/wiki_api.dart';

class WikiSearchDelegate extends SearchDelegate<String?> {
  final WikiApi api;

  WikiSearchDelegate({required this.api})
      : super(
          searchFieldLabel: 'Search wiki…',
          keyboardType: TextInputType.text,
        );

  @override
  List<Widget>? buildActions(BuildContext context) {
    return [
      if (query.isNotEmpty)
        IconButton(
          icon: const Icon(Icons.clear),
          onPressed: () => query = '',
        ),
    ];
  }

  @override
  Widget? buildLeading(BuildContext context) {
    return IconButton(
      icon: const Icon(Icons.arrow_back),
      onPressed: () => close(context, null),
    );
  }

  @override
  Widget buildResults(BuildContext context) =>
      _buildSearchResults(context);

  @override
  Widget buildSuggestions(BuildContext context) =>
      _buildSearchResults(context);

  Widget _buildSearchResults(BuildContext context) {
    if (query.isEmpty) {
      return Center(
        child: Text(
          'Type to search pages',
          style: TextStyle(
            color: Theme.of(context)
                .extension<UrsaColors>()!
                .textLowContrast,
          ),
        ),
      );
    }

    return FutureBuilder<List<WikiPage>>(
      future: api.search(query),
      builder: (context, snapshot) {
        if (snapshot.connectionState == ConnectionState.waiting) {
          return const Center(child: CircularProgressIndicator());
        }

        if (snapshot.hasError) {
          return Center(
            child: Text('Error: ${snapshot.error}'),
          );
        }

        final results = snapshot.data ?? [];

        if (results.isEmpty) {
          return Center(
            child: Text(
              'No results for "$query"',
              style: TextStyle(
                color: Theme.of(context)
                    .extension<UrsaColors>()!
                    .textLowContrast,
              ),
            ),
          );
        }

        return ListView.separated(
          padding: const EdgeInsets.symmetric(vertical: 8),
          itemCount: results.length,
          separatorBuilder: (_, __) => const Divider(height: 1),
          itemBuilder: (context, index) {
            final page = results[index];
            return ListTile(
              leading: Icon(
                Icons.description_outlined,
                color: Theme.of(context)
                    .extension<UrsaColors>()!
                    .accent9,
              ),
              title: Text(page.title),
              subtitle: page.tags.isNotEmpty
                  ? Text(page.tags.join(', '),
                      style: const TextStyle(fontSize: 11))
                  : null,
              onTap: () => close(context, page.slug),
            );
          },
        );
      },
    );
  }
}
