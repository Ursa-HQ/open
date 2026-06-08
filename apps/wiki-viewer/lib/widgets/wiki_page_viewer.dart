/// Page viewer — renders HTML content with wikilink navigation and backlinks.

import 'package:flutter/material.dart';
import 'package:flutter_markdown/flutter_markdown.dart';
import 'package:ursahq_design_system/ursahq_design_system.dart';

import '../models/wiki_models.dart';

class WikiPageViewer extends StatelessWidget {
  final WikiPage page;
  final void Function(String slug) onNavigate;
  final UrsaColors c;

  const WikiPageViewer({
    super.key,
    required this.page,
    required this.onNavigate,
    required this.c,
  });

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // ── Title Bar ──
        Container(
          width: double.infinity,
          padding: const EdgeInsets.fromLTRB(32, 24, 32, 16),
          decoration: BoxDecoration(
            border: Border(
              bottom: BorderSide(color: c.borderSubtle, width: 1),
            ),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // Title
              Text(
                page.title,
                style: UrsaTypography.headlineSmall?.copyWith(
                  color: c.textHighContrast,
                  fontWeight: FontWeight.w700,
                ),
              ),
              if (page.tags.isNotEmpty) ...[
                const SizedBox(height: 8),
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: page.tags.map((tag) {
                    return Container(
                      padding: const EdgeInsets.symmetric(
                          horizontal: 8, vertical: 2),
                      decoration: BoxDecoration(
                        color: c.accent9.withValues(alpha: 0.12),
                        borderRadius: BorderRadius.circular(4),
                      ),
                      child: Text(
                        tag,
                        style: TextStyle(
                          color: c.accent11,
                          fontSize: 11,
                          fontWeight: FontWeight.w500,
                        ),
                      ),
                    );
                  }).toList(),
                ),
              ],
            ],
          ),
        ),

        // ── Page Body ──
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(32),
            child: _buildBody(context),
          ),
        ),

        // ── Backlinks ──
        if (page.backlinks.isNotEmpty)
          Container(
            width: double.infinity,
            padding: const EdgeInsets.fromLTRB(32, 12, 32, 24),
            decoration: BoxDecoration(
              border: Border(
                top: BorderSide(color: c.borderSubtle, width: 1),
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Linked from ${page.backlinks.length} page${page.backlinks.length == 1 ? '' : 's'}',
                  style: UrsaTypography.labelSmall?.copyWith(
                    color: c.textLowContrast,
                    fontWeight: FontWeight.w600,
                    fontSize: 11,
                  ),
                ),
                const SizedBox(height: 6),
                Wrap(
                  spacing: 8,
                  runSpacing: 4,
                  children: page.backlinks.map((slug) {
                    return Material(
                      color: Colors.transparent,
                      child: InkWell(
                        borderRadius: BorderRadius.circular(4),
                        onTap: () => onNavigate(slug),
                        hoverColor: c.interactiveDefault,
                        child: Padding(
                          padding: const EdgeInsets.symmetric(
                              horizontal: 8, vertical: 4),
                          child: Text(
                            _formatSlug(slug),
                            style: TextStyle(
                              color: c.accent9,
                              fontSize: 12,
                              decoration: TextDecoration.underline,
                            ),
                          ),
                        ),
                      ),
                    );
                  }).toList(),
                ),
              ],
            ),
          ),
      ],
    );
  }

  Widget _buildBody(BuildContext context) {
    // We use MarkdownBody from flutter_markdown to render.
    // Since the API returns HTML, we'd ideally use a webview, but
    // MarkdownBody gives us theme-consistent rendering.
    // For wiki urls: we convert the body_html markdown back to MD
    // or we can do both HTML rendering.
    // Strategy: the API could return both body_markdown and body_html.
    // For now use MarkdownBody with our theme data.

    return MarkdownBody(
      data: page.bodyHtml
          .replaceAll(RegExp(r'<[^>]*>'), '') // strip HTML for markdown renderer
          .replaceAll('&amp;', '&')
          .replaceAll('&lt;', '<')
          .replaceAll('&gt;', '>')
          .replaceAll('&quot;', '"'),
      styleSheet: MarkdownStyleSheet(
        h1: TextStyle(
          color: c.textHighContrast,
          fontSize: 24,
          fontWeight: FontWeight.w700,
        ),
        h2: TextStyle(
          color: c.textHighContrast,
          fontSize: 20,
          fontWeight: FontWeight.w600,
        ),
        h3: TextStyle(
          color: c.textHighContrast,
          fontSize: 16,
          fontWeight: FontWeight.w600,
        ),
        p: TextStyle(
          color: c.textHighContrast,
          fontSize: 14,
          height: 1.6,
        ),
        code: TextStyle(
          color: c.accent9,
          fontSize: 13,
          backgroundColor: c.backgroundSubtle,
        ),
        codeblockDecoration: BoxDecoration(
          color: c.backgroundSubtle,
          borderRadius: BorderRadius.circular(6),
          border: Border.all(color: c.borderSubtle),
        ),
        blockquoteDecoration: BoxDecoration(
          border: Border(left: BorderSide(color: c.accent9, width: 3)),
          color: c.interactiveDefault.withValues(alpha: 0.3),
        ),
        a: TextStyle(color: c.accent9, decoration: TextDecoration.underline),
        listBullet: TextStyle(color: c.textLowContrast),
        horizontalRuleDecoration: BoxDecoration(
          border: Border(top: BorderSide(color: c.borderSubtle)),
        ),
        tableBorder: TableBorder.all(color: c.borderSubtle, width: 1),
        tableHead: TextStyle(
          color: c.textHighContrast,
          fontWeight: FontWeight.w600,
        ),
        tableBody: TextStyle(color: c.textHighContrast),
      ),
      onTapLink: (text, href, title) {
        if (href != null && href.startsWith('/wiki/page/')) {
          final slug = href.replaceFirst('/wiki/page/', '');
          onNavigate(slug);
        }
      },
    );
  }

  String _formatSlug(String slug) {
    return slug
        .split('/')
        .last
        .replaceAll('-', ' ')
        .replaceAll('_', ' ')
        .split(' ')
        .map((w) => w.isEmpty ? '' : '${w[0].toUpperCase()}${w.substring(1)}')
        .join(' ');
  }
}
