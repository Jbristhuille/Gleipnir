import assert from 'node:assert/strict';
import { test } from 'node:test';
import { linkTickets, parseTicket } from '../src/tickets.js';

function ticket(id, state, blockedBy) {
  const field = blockedBy === undefined ? '' : `blocked_by: ${blockedBy}\n`;
  const source = `---\nid: ${id}\ntitle: Title: ${id}\narea: docs\n${field}---\n\nBody\n`;
  return parseTicket({ fileName: `${id}-name.md`, state, source });
}

test('reads the fields and the body', () => {
  const result = ticket('T-003', 'backlog', '[T-001, T-002]');
  assert.equal(result.title, 'Title: T-003');
  assert.deepEqual(result.blockedBy, ['T-001', 'T-002']);
  assert.equal(result.body.trim(), 'Body');
  assert.deepEqual(result.issues, []);
});

test('reads files with Windows line endings', () => {
  const source = '---\r\nid: T-001\r\ntitle: A\r\nblocked_by: []\r\n---\r\n\r\nBody\r\n';
  const result = parseTicket({ fileName: 'T-001-a.md', state: 'backlog', source });
  assert.equal(result.title, 'A');
  assert.deepEqual(result.issues, []);
});

test('is blocked only by tickets that are not done', () => {
  const [, , c] = linkTickets([
    ticket('T-001', 'done', '[]'),
    ticket('T-002', 'active', '[]'),
    ticket('T-003', 'backlog', '[T-001, T-002]'),
  ]);
  assert.deepEqual(c.openBlockers, ['T-002']);
});

test('knows which tickets it blocks', () => {
  const [a] = linkTickets([
    ticket('T-001', 'backlog', '[]'),
    ticket('T-002', 'backlog', '[T-001]'),
    ticket('T-003', 'backlog', '[T-001]'),
  ]);
  assert.deepEqual(a.blocks, ['T-002', 'T-003']);
});

test('reports an unknown blocker and stays blocked', () => {
  const [a] = linkTickets([ticket('T-001', 'backlog', '[T-999]')]);
  assert.deepEqual(a.openBlockers, ['T-999']);
  assert.match(a.issues[0], /T-999 n'existe pas/);
});

test('reports circular dependencies, only on the tickets in the loop', () => {
  const [a, b, c] = linkTickets([
    ticket('T-001', 'backlog', '[T-002]'),
    ticket('T-002', 'backlog', '[T-001]'),
    ticket('T-003', 'backlog', '[T-001]'),
  ]);
  assert.match(a.issues[0], /circulaire/);
  assert.match(b.issues[0], /circulaire/);
  assert.deepEqual(c.issues, []);
});

test('reports a missing or unreadable blocked_by, except for old closed tickets', () => {
  assert.match(ticket('T-001', 'backlog').issues[0], /absent/);
  assert.match(ticket('T-001', 'backlog', 'T-002').issues[0], /illisible/);
  assert.deepEqual(ticket('T-001', 'done').issues, []);
});

test('reports duplicate and mismatched identifiers', () => {
  const [a] = linkTickets([ticket('T-001', 'done', '[]'), ticket('T-001', 'backlog', '[]')]);
  assert.match(a.issues[0], /plusieurs tickets/);

  const source = '---\nid: T-002\nblocked_by: []\n---\n';
  const other = parseTicket({ fileName: 'T-001-a.md', state: 'backlog', source });
  assert.match(other.issues[0], /ne correspond pas/);
});
