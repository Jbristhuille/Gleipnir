// Markdown to HTML conversion, with links rewritten to the viewer's own URLs.

import path from 'node:path';
import { Marked } from 'marked';

export function escapeHtml(text) {
  return String(text).replace(/[&<>"']/g, (char) => `&#${char.charCodeAt(0)};`);
}

/** Same anchors as GitHub, so that links work in both places. */
export function slugify(text) {
  return text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc}\- ]/gu, '')
    .replaceAll(' ', '-');
}

/**
 * @param source   Markdown text.
 * @param filePath Path of the file from the repository root, with forward slashes.
 * @param urlFor   Gives the viewer URL of a repository file, or undefined if it is not served.
 * @param ticketUrl Gives the URL of a ticket id, or undefined if it does not exist.
 */
export function renderMarkdown(source, { filePath, urlFor, ticketUrl }) {
  const slugs = new Map();

  const ticketReference = {
    name: 'ticketReference',
    level: 'inline',
    start: (text) => text.match(/\bT-\d{3,}\b/)?.index,
    tokenizer(text) {
      const id = /^T-\d{3,}\b/.exec(text)?.[0];
      if (id && !this.lexer.state.inLink && ticketUrl(id)) {
        return { type: 'ticketReference', raw: id, id };
      }
    },
    renderer: ({ id }) => `<a href="${escapeHtml(ticketUrl(id))}">${id}</a>`,
  };

  const renderer = {
    heading({ tokens, depth, text }) {
      const base = slugify(text.replace(/[`*]/g, ''));
      const count = slugs.get(base) ?? 0;
      slugs.set(base, count + 1);
      const slug = count === 0 ? base : `${base}-${count}`;
      return `<h${depth} id="${escapeHtml(slug)}">${this.parser.parseInline(tokens)}</h${depth}>\n`;
    },
    link({ href, tokens }) {
      const label = this.parser.parseInline(tokens);
      const target = resolveLink(href, filePath, urlFor);
      return target
        ? `<a href="${escapeHtml(target)}">${label}</a>`
        : `<span class="broken" title="Lien introuvable : ${escapeHtml(href)}">${label}</span>`;
    },
    // The files only contain Markdown: raw HTML is displayed as text.
    html: ({ text }) => escapeHtml(text),
  };

  return new Marked({ renderer, extensions: [ticketReference] }).parse(source);
}

function resolveLink(href, filePath, urlFor) {
  if (href.startsWith('#') || /^(https?|mailto):/i.test(href)) return href;
  if (/^[a-z][a-z\d+.-]*:/i.test(href)) return undefined;

  const [target, anchor] = href.split('#');
  const url = urlFor(path.posix.join(path.posix.dirname(filePath), safeDecode(target)));
  return url && (anchor ? `${url}#${anchor}` : url);
}

function safeDecode(text) {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}
