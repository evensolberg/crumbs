import { test } from 'node:test';
import assert from 'node:assert/strict';
import { withRecentStore } from './web/stores.js';

const twenty = Array.from({ length: 20 }, (_, i) => `/a/store-${String(i).padStart(2, '0')}/.crumbs`);

test('keeps a store that sorts last when 20 are already saved (cr-6ju)', () => {
  const result = withRecentStore(twenty, '/z/vsm-studio/.crumbs');
  assert.equal(result.length, 21);
  assert.ok(result.includes('/z/vsm-studio/.crumbs'));
});

test('sorts case-insensitively', () => {
  assert.deepEqual(
    withRecentStore(['/b/.crumbs', '/C/.crumbs'], '/a/.crumbs'),
    ['/a/.crumbs', '/b/.crumbs', '/C/.crumbs'],
  );
});

test('does not add a store that is already saved', () => {
  assert.deepEqual(withRecentStore(['/a/.crumbs'], '/a/.crumbs'), ['/a/.crumbs']);
});

test('does not mutate the input list', () => {
  const input = ['/b/.crumbs'];
  withRecentStore(input, '/a/.crumbs');
  assert.deepEqual(input, ['/b/.crumbs']);
});
