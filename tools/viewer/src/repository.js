// Reads the documentation and the tickets. Nothing is cached: every page shows the current files.

import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { STATES, linkTickets, parseTicket } from './tickets.js';

// Files outside docs/ and the state folders that the documentation may link to.
const OTHER_PAGES = ['README.md', 'CLAUDE.md', 'LICENSE', 'tasks/TEMPLATE.md'];

export async function loadTickets(root) {
  const tickets = [];
  for (const state of STATES) {
    const folder = path.join(root, 'tasks', state);
    for (const fileName of await listFiles(folder)) {
      if (!fileName.endsWith('.md')) continue;
      const source = await readFile(path.join(folder, fileName), 'utf8');
      tickets.push(parseTicket({ fileName, state, source }));
    }
  }
  return linkTickets(tickets);
}

/** Returns every readable page as { filePath, title, source }, docs/README.md first. */
export async function loadPages(root) {
  const docs = (await listFiles(path.join(root, 'docs'), { recursive: true }))
    .map((file) => `docs/${file.replaceAll('\\', '/')}`)
    .filter((file) => file.endsWith('.md'))
    .sort((a, b) => rank(a) - rank(b) || a.localeCompare(b, 'en'));

  const pages = [];
  for (const filePath of [...docs, ...OTHER_PAGES]) {
    try {
      const source = await readFile(path.join(root, filePath), 'utf8');
      const title = /^# (.+?)\s*$/m.exec(source)?.[1] ?? path.posix.basename(filePath);
      pages.push({ filePath, title, source });
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
    }
  }
  return pages;
}

// Entry point, then top-level pages, then subfolders.
function rank(filePath) {
  if (filePath === 'docs/README.md') return 0;
  return filePath.split('/').length === 2 ? 1 : 2;
}

async function listFiles(folder, options) {
  try {
    return await readdir(folder, options);
  } catch (error) {
    if (error.code === 'ENOENT') return [];
    throw error;
  }
}
