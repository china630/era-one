'use strict';

const assert = require('assert');
const { paginate, pageBox } = require('./page-flow.js');

function ids(pages) {
  return pages.map((page) => page.filter((item) => !item.breakBefore).map((item) => item.id));
}

const one = paginate(
  [
    { id: 'a', height: 40 },
    { id: 'b', height: 40 },
  ],
  150
);
assert.deepStrictEqual(ids(one), [['a', 'b']]);

const overflow = paginate(
  [
    { id: 'a', height: 100 },
    { id: 'b', height: 100 },
  ],
  150
);
assert.deepStrictEqual(ids(overflow), [['a'], ['b']]);

const broken = paginate(
  [
    { id: 'a', height: 40 },
    { id: 'br', height: 8, breakBefore: true },
    { id: 'b', height: 40 },
  ],
  400
);
assert.deepStrictEqual(ids(broken), [['a'], ['b']]);

const leading = paginate(
  [
    { id: 'br', height: 8, breakBefore: true },
    { id: 'a', height: 20 },
  ],
  200
);
assert.deepStrictEqual(ids(leading), [[], ['a']]);

const huge = paginate(
  [
    { id: 'big', height: 800 },
    { id: 'next', height: 20 },
  ],
  150
);
assert.deepStrictEqual(ids(huge), [['big'], ['next']]);

const empty = paginate([], 200);
assert.deepStrictEqual(ids(empty), [[]]);

const box = pageBox({ size: 'a4', orientation: 'portrait', margins_mm: 20 });
assert.strictEqual(box.w, 794);
assert.strictEqual(box.h, 1123);
assert.ok(box.contentH < box.h);
assert.ok(box.contentH > 200);

const letter = pageBox({ size: 'letter', orientation: 'landscape', margins_mm: 20 });
assert.strictEqual(letter.w, 1056);
assert.strictEqual(letter.h, 816);

console.log('page-flow.test.js ok');
