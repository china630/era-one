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

const { metricsFor, wrapPlain, takeLineCount, paginateFlows } = require('./page-flow.js');

const a4 = metricsFor({ size: 'a4', orientation: 'portrait', margins_mm: 20 }, false);
assert.strictEqual(a4.charsPerLine, 87);
assert.strictEqual(a4.linesPerPage, 42);
assert.strictEqual(a4.widow, 2);
assert.strictEqual(metricsFor({ size: 'a4', orientation: 'portrait', margins_mm: 20 }, true).linesPerPage, 41);

const wrapped = wrapPlain('abcdefghijXY', 5).map((l) => l.text);
assert.deepStrictEqual(wrapped, ['abcde', 'fghij', 'XY']);
const hard = wrapPlain('ab\ncd', 10);
assert.strictEqual(hard[1].start, 3);
assert.strictEqual(hard[1].text, 'cd');

assert.strictEqual(takeLineCount(5, 4, 4, 2, 2, true), 3);
assert.strictEqual(takeLineCount(6, 1, 4, 2, 2, false), 0);
assert.strictEqual(takeLineCount(3, 2, 4, 2, 2, false), 0);
assert.strictEqual(takeLineCount(3, 4, 4, 2, 2, true), 3);

const flows = [
  {
    kind: 'para',
    id: 'p',
    text: 'abcde',
    lines: wrapPlain('abcde', 1),
  },
];
const splitPages = paginateFlows(flows, { linesPerPage: 4, widow: 2, orphan: 2 });
assert.strictEqual(splitPages.length, 2);
assert.strictEqual(splitPages[0][0].lines.length, 3);
assert.strictEqual(splitPages[1][0].lines.length, 2);

console.log('page-flow.test.js ok');
