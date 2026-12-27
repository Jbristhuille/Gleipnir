// HTTP routes. Only GET requests, only pages found by the repository module.

import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { loadPages, loadTickets } from './repository.js';
import { boardView, messageView, pageView, ticketView } from './views.js';

const ASSETS = {
  '/style.css': { type: 'text/css', file: new URL('./style.css', import.meta.url) },
  '/back.js': { type: 'text/javascript', file: new URL('./back.js', import.meta.url) },
};

export function createApp(root) {
  return createServer(async (request, response) => {
    let result;
    try {
      result = await route(root, request);
    } catch (error) {
      console.error(error);
      result = html(500, messageView('Erreur', error.message));
    }
    response.writeHead(result.status, {
      'Content-Type': `${result.type}; charset=utf-8`,
      'Cache-Control': 'no-store',
      'Content-Security-Policy': "default-src 'none'; style-src 'self'; script-src 'self'; img-src 'self'",
    });
    response.end(result.body);
  });
}

async function route(root, request) {
  if (request.method !== 'GET') return html(405, messageView('Méthode refusée', 'Cet outil est en lecture seule.'));

  let pathname;
  try {
    pathname = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
  } catch {
    return html(400, messageView('Adresse invalide', 'Cette adresse ne peut pas être lue.'));
  }
  if (Object.hasOwn(ASSETS, pathname)) {
    const { type, file } = ASSETS[pathname];
    return { status: 200, type, body: await readFile(file) };
  }

  const [tickets, pages] = await Promise.all([loadTickets(root), loadPages(root)]);
  if (pathname === '/') return html(200, boardView({ tickets }));

  if (pathname.startsWith('/tickets/')) {
    const ticket = tickets.find(({ id }) => id === pathname.slice('/tickets/'.length));
    if (ticket) return html(200, ticketView({ ticket, tickets, pages }));
  }
  if (pathname.startsWith('/pages/')) {
    const page = pages.find(({ filePath }) => filePath === pathname.slice('/pages/'.length));
    if (page) return html(200, pageView({ page, tickets, pages }));
  }
  return html(404, messageView('Page introuvable', 'Aucun fichier ne correspond à cette adresse.'));
}

function html(status, body) {
  return { status, type: 'text/html', body };
}
