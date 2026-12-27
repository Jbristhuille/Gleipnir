// HTML of each page. The interface is in French, like the documentation.

import { escapeHtml, renderMarkdown } from './markdown.js';

const STATE_LABELS = { backlog: 'Backlog', active: 'En cours', done: 'Terminé' };

// Works without JavaScript too; see back.js for its behaviour.
const BACK_LINK = '<a class="back" href="/">← Retour</a>';

const ticketHref = (id) => `/tickets/${encodeURIComponent(id)}`;
const pageHref = (filePath) => `/pages/${filePath.split('/').map(encodeURIComponent).join('/')}`;

export function boardView({ tickets }) {
  const columns = Object.entries(STATE_LABELS).map(([state, label]) => {
    const cards = tickets.filter((ticket) => ticket.state === state);
    // Most recent first once done; oldest first while waiting.
    if (state === 'done') cards.reverse();
    return `<section class="column">
      <h2>${label} <span class="count">${cards.length}</span></h2>
      ${cards.map(card).join('\n') || '<p class="muted">Aucun ticket</p>'}
    </section>`;
  });
  return layout('Tickets', 'tickets', `<main class="board">${columns.join('\n')}</main>`);
}

function card(ticket) {
  return `<article class="card">
    <div class="meta"><span class="id">${escapeHtml(ticket.id)}</span><span class="area">${escapeHtml(ticket.area)}</span></div>
    <h3><a href="${ticketHref(ticket.id)}">${escapeHtml(ticket.title)}</a></h3>
    ${status(ticket)}
    ${issueList(ticket)}
  </article>`;
}

function status(ticket) {
  if (ticket.state === 'done') return '';
  if (ticket.openBlockers.length > 0) {
    return `<p class="status blocked">Bloqué par ${escapeHtml(ticket.openBlockers.join(', '))}</p>`;
  }
  return ticket.state === 'backlog' ? '<p class="status ready">Prêt</p>' : '';
}

function issueList(ticket) {
  return ticket.issues.map((issue) => `<p class="status issue">⚠ ${escapeHtml(issue)}</p>`).join('\n');
}

export function ticketView({ ticket, tickets, pages }) {
  const content = renderMarkdown(ticket.body, {
    filePath: `tasks/${ticket.state}/${ticket.fileName}`,
    ...linkResolvers(tickets, pages),
  });
  const body = `<div class="with-back">
    ${BACK_LINK}
    <main class="document">
    <p class="meta"><span class="id">${escapeHtml(ticket.id)}</span>
      <span class="badge ${ticket.state}">${STATE_LABELS[ticket.state]}</span>
      <span class="area">${escapeHtml(ticket.area)}</span>
      <span>Créé le ${escapeHtml(ticket.created)}</span></p>
    <h1>${escapeHtml(ticket.title)}</h1>
    ${status(ticket)}
    ${issueList(ticket)}
    <div class="relations">
      ${relation('Bloqué par', ticket.blockedBy, tickets)}
      ${relation('Bloque', ticket.blocks, tickets)}
    </div>
    ${content}
    </main>
  </div>`;
  return layout(`${ticket.id} ${ticket.title}`, 'tickets', body);
}

function relation(label, ids, tickets) {
  const items = ids.map((id) => {
    const target = tickets.find((ticket) => ticket.id === id);
    if (!target) return `<li>${escapeHtml(id)} <span class="muted">(introuvable)</span></li>`;
    return `<li><a href="${ticketHref(id)}">${escapeHtml(`${id} ${target.title}`)}</a>
      <span class="muted">(${STATE_LABELS[target.state].toLowerCase()})</span></li>`;
  });
  return `<section><h2>${label}</h2>${items.length > 0 ? `<ul>${items.join('\n')}</ul>` : '<p class="muted">Aucun ticket</p>'}</section>`;
}

export function pageView({ page, tickets, pages }) {
  const content = renderMarkdown(page.source, {
    filePath: page.filePath,
    ...linkResolvers(tickets, pages),
  });
  const body = `<div class="with-menu">
    ${menu(pages, page)}
    <main class="document"><p class="meta">${escapeHtml(page.filePath)}</p>${content}</main>
  </div>`;
  return layout(page.title, 'docs', body);
}

function menu(pages, current) {
  const groups = Map.groupBy(
    pages.filter(({ filePath }) => filePath.startsWith('docs/')),
    ({ filePath }) => filePath.split('/').slice(1, -1).join('/'),
  );
  const sections = [...groups].map(([folder, items]) => {
    const links = items.map((page) => {
      const active = page.filePath === current.filePath ? ' aria-current="page"' : '';
      return `<li><a href="${pageHref(page.filePath)}"${active}>${escapeHtml(page.title)}</a></li>`;
    });
    return `${folder ? `<h2>${escapeHtml(folder)}</h2>` : ''}<ul>${links.join('\n')}</ul>`;
  });
  return `<nav class="menu" aria-label="Documentation">${BACK_LINK}${sections.join('\n')}</nav>`;
}

export function messageView(title, message) {
  return layout(title, '', `<main class="document"><h1>${escapeHtml(title)}</h1><p>${escapeHtml(message)}</p></main>`);
}

function linkResolvers(tickets, pages) {
  return {
    ticketUrl: (id) => (tickets.some((ticket) => ticket.id === id) ? ticketHref(id) : undefined),
    urlFor(filePath) {
      if (pages.some((page) => page.filePath === filePath)) return pageHref(filePath);
      const ticket = tickets.find((item) => `tasks/${item.state}/${item.fileName}` === filePath);
      return ticket && ticketHref(ticket.id);
    },
  };
}

function layout(title, section, body) {
  const link = (href, name, label) =>
    `<a href="${href}"${name === section ? ' aria-current="true"' : ''}>${label}</a>`;
  return `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escapeHtml(title)} — Gleipnir</title>
  <link rel="stylesheet" href="/style.css">
  <script src="/back.js" defer></script>
</head>
<body>
  <header class="top"><strong>Gleipnir</strong>
    <nav>${link('/', 'tickets', 'Tickets')}${link('/pages/docs/README.md', 'docs', 'Documentation')}</nav>
  </header>
  ${body}
</body>
</html>`;
}
