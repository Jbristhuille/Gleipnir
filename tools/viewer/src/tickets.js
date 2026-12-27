// Ticket parsing and dependency rules. Pure functions, no file access.

export const STATES = ['backlog', 'active', 'done'];

/** Splits a Markdown file into its front matter fields (raw strings) and its body. */
export function parseFrontMatter(source) {
  const match = /^\uFEFF?---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/.exec(source);
  if (!match) return { fields: {}, body: source };

  const fields = {};
  for (const line of match[1].split(/\r?\n/)) {
    const field = /^(\w+):\s*(.*?)\s*$/.exec(line);
    if (field) fields[field[1]] = field[2];
  }
  return { fields, body: source.slice(match[0].length) };
}

/** Builds a ticket from a file. Format problems are collected in `issues`, never thrown. */
export function parseTicket({ fileName, state, source }) {
  const { fields, body } = parseFrontMatter(source);
  const fileId = /^T-\d+/.exec(fileName)?.[0];
  const id = fileId ?? fields.id ?? fileName;
  const issues = [];

  if (fields.id !== id) {
    issues.push(`L'identifiant « ${fields.id ?? 'absent'} » ne correspond pas au nom du fichier.`);
  }

  let blockedBy = [];
  const list = /^\[(.*)\]$/.exec(fields.blocked_by ?? '');
  if (list) {
    blockedBy = [...new Set(list[1].split(',').map((item) => item.trim()).filter(Boolean))];
  } else if (fields.blocked_by !== undefined) {
    issues.push('Le champ blocked_by est illisible : une liste est attendue, comme [T-001, T-002].');
  } else if (state !== 'done') {
    // Tickets closed before the field existed do not have it.
    issues.push('Le champ blocked_by est absent.');
  }

  return {
    id,
    state,
    fileName,
    title: fields.title || id,
    area: fields.area ?? '',
    created: fields.created ?? '',
    blockedBy,
    issues,
    body,
  };
}

/**
 * Adds to each ticket what can only be known by looking at the others:
 * `openBlockers` (ids still preventing work) and `blocks` (ids waiting for it).
 */
export function linkTickets(tickets) {
  const byId = new Map();
  for (const ticket of tickets) {
    if (!byId.has(ticket.id)) byId.set(ticket.id, ticket);
  }

  return tickets
    .map((ticket) => {
      const issues = [...ticket.issues];
      if (tickets.some((other) => other !== ticket && other.id === ticket.id)) {
        issues.push(`L'identifiant ${ticket.id} est utilisé par plusieurs tickets.`);
      }
      for (const id of ticket.blockedBy) {
        if (!byId.has(id)) issues.push(`Le ticket bloquant ${id} n'existe pas.`);
      }
      if (waitsForItself(ticket, byId)) {
        issues.push("Dépendance circulaire : ce ticket s'attend lui-même.");
      }

      return {
        ...ticket,
        issues,
        openBlockers: ticket.blockedBy.filter((id) => byId.get(id)?.state !== 'done'),
        blocks: tickets.filter((other) => other.blockedBy.includes(ticket.id)).map((other) => other.id),
      };
    })
    .sort((a, b) => a.id.localeCompare(b.id, 'en', { numeric: true }));
}

function waitsForItself(ticket, byId) {
  const visited = new Set();
  const pending = [...ticket.blockedBy];
  while (pending.length > 0) {
    const id = pending.pop();
    if (id === ticket.id) return true;
    if (visited.has(id)) continue;
    visited.add(id);
    pending.push(...(byId.get(id)?.blockedBy ?? []));
  }
  return false;
}
