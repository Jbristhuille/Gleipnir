import assert from 'node:assert/strict';
import { test } from 'node:test';
import { renderMarkdown } from '../src/markdown.js';

const render = (source) =>
  renderMarkdown(source, {
    filePath: 'docs/games/snake.md',
    urlFor: (file) => (file === 'docs/vision.md' ? '/pages/docs/vision.md' : undefined),
    ticketUrl: (id) => (id === 'T-001' ? '/tickets/T-001' : undefined),
  });

test('rewrites relative links and keeps anchors', () => {
  assert.match(render('[a](../vision.md#but)'), /href="\/pages\/docs\/vision.md#but"/);
});

test('marks links to missing files and unsafe links as broken', () => {
  assert.match(render('[a](missing.md)'), /class="broken"/);
  assert.match(render('[a](javascript:alert)'), /class="broken"/);
});

test('gives headings the same anchors as GitHub', () => {
  assert.match(render("## L'état des `tickets`, à jour"), /id="létat-des-tickets-à-jour"/);
});

test('links known tickets, but not inside code or links', () => {
  assert.match(render('voir T-001.'), /<a href="\/tickets\/T-001">T-001<\/a>/);
  assert.doesNotMatch(render('voir T-999 et `T-001`'), /<a /);
  assert.equal(render('[T-001](https://example.org)').match(/<a /g).length, 1);
});

test('displays raw HTML as text', () => {
  assert.doesNotMatch(render('<script>alert(1)</script>'), /<script>/);
});
