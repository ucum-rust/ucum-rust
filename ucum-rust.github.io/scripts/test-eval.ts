// Conformance test for `#lib/ucum-eval.js`: runs every validation, display-name,
// and conversion case from UCUM's UcumFunctionalTests.xml against the pure
// TypeScript evaluator used by the website.

import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createEvaluator, formatNumber } from '../src/lib/ucum-eval.ts';
import type { Table } from '../src/lib/units.ts';

const siteRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const unitsPath = join(siteRoot, 'src/lib/generated/units.json');
const suiteCandidates = [
	join(siteRoot, '../ucum-core/tests/data/UcumFunctionalTests.xml'),
	join(siteRoot, '.monorepo/ucum-core/tests/data/UcumFunctionalTests.xml')
];
const suitePath = suiteCandidates.find((p) => existsSync(p));
if (!suitePath) {
	throw new Error('UcumFunctionalTests.xml not found; expected in ../ucum-core/tests/data or .monorepo/ucum-core/tests/data');
}

const table = JSON.parse(readFileSync(unitsPath, 'utf8')) as Table;
const suite = readFileSync(suitePath, 'utf8').replace(/<!--[\s\S]*?-->/g, '');
const ucum = createEvaluator(table);

function decode(text: string): string {
	return text
		.replace(/&#(\d+);/g, (_, n: string) => String.fromCodePoint(Number(n)))
		.replace(/&quot;/g, '"')
		.replace(/&apos;/g, "'")
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&amp;/g, '&');
}

function cases(section: string): Array<Record<string, string>> {
	const open = `<${section}>`;
	const close = `</${section}>`;
	const start = suite.indexOf(open);
	const end = suite.indexOf(close, start);
	assert.notEqual(start, -1, `missing section ${section}`);
	assert.notEqual(end, -1, `missing end of section ${section}`);
	const body = suite.slice(start + open.length, end);
	const out: Array<Record<string, string>> = [];
	const caseRe = /<case\b([^>]*?)\/>/g;
	for (const match of body.matchAll(caseRe)) {
		const attrs: Record<string, string> = {};
		const attrRe = /([A-Za-z0-9_:-]+)="([^"]*)"/g;
		for (const am of match[1].matchAll(attrRe)) {
			attrs[am[1]] = decode(am[2]);
		}
		out.push(attrs);
	}
	return out;
}

function matches(actual: number, expected: string): boolean {
	const target = Number(expected);
	const parts = expected.split(/[eE]/);
	const mantissa = parts[0] ?? expected;
	const exponent = parts[1] ? Number(parts[1]) : 0;
	const dot = mantissa.indexOf('.');
	const decimals = dot === -1 ? 0 : mantissa.length - dot - 1;
	const lastDigit = 10 ** (exponent - decimals);
	const tolerance = Math.max(0.5 * lastDigit, 1e-12 * Math.abs(target));
	return Math.abs(actual - target) <= tolerance;
}

// 1. All 570 UCUM validation cases
const validation = cases('validation');
assert.equal(validation.length, 570);
for (const c of validation) {
	const expected = c.valid === 'true';
	const res = ucum.validate(c.unit);
	assert.equal(res.ok, expected, `validation ${c.id} (${c.unit}): ${res.error ?? ''}`);
}

// 2. All 9 UCUM display-name cases
const display = cases('displayNameGeneration');
assert.equal(display.length, 9);
for (const c of display) {
	assert.equal(ucum.displayName(c.unit), c.display, `display ${c.id}`);
}

// 3. All 30 UCUM conversion cases
const conversion = cases('conversion');
assert.equal(conversion.length, 30);
// Case 3-124 expects the exact pre-2019 [mu_0]; UCUM 2.3 has the measured value
// (spec/01 rule 3, ucum-core/tests/functional).
const superseded = new Map([['3-124', { suite: '0.00125663706143591729538506', table: '0.00125663706127' }]]);
for (const c of conversion) {
	const res = ucum.convert(Number(c.value), c.srcUnit, c.dstUnit);
	assert.equal(res.ok, true, `convert ${c.id}: ${res.error ?? ''}`);
	const changed = superseded.get(c.id);
	if (changed) assert.equal(c.outcome, changed.suite, `case ${c.id} changed in the suite`);
	const outcome = changed?.table ?? c.outcome;
	assert.equal(
		matches(res.value!, outcome),
		true,
		`convert ${c.id}: got ${res.value}, expected ${outcome}`
	);
}

// 4. Edge cases & formatNumber parity
assert.equal(ucum.convert(1, '[in_i]', 'cm').formatted, '2.54');
assert.equal(ucum.convert(37, 'Cel', '[degF]').formatted, '98.6');
assert.equal(ucum.convert(1, 'kCel', 'K').formatted, '1273.15');
assert.equal(ucum.convert(1000, 'mCel', 'Cel').formatted, '1');
assert.equal(ucum.convert(-7, 'B', '10*-9').formatted, '100');
assert.equal(ucum.convert(1, '10*401', '10^400').formatted, '10');
assert.equal(ucum.convert(90, 'deg', '%[slope]').ok, false);
assert.equal(ucum.convert(-2, '[m/s2/Hz^(1/2)]', 'm2/s4/Hz').ok, false);
assert.equal(ucum.convert(1e308, "1000.[p'diop]", 'rad').ok, false);
assert.equal(ucum.convert(1, '[iU]', '[CFU]').ok, false);
assert.equal(ucum.inspect('MG/DL', true).normalized, 'mg/dl');
assert.equal(ucum.inspect('Cel').canonical, null);
assert.equal(ucum.inspect('N').canonical, '1000 g.m.s-2');
assert.equal(formatNumber(-0), '0');
assert.equal(formatNumber(1e24), '1e24');
assert.equal(formatNumber(1e-7), '1e-7');

// 5. The listed example conversions are case-sensitive, so loading one has to
// clear the case-insensitive option: with it set, some of them fail.
assert.equal(ucum.convert(120, 'mm[Hg]', 'kPa', true).ok, false);
const home = readFileSync(join(siteRoot, 'src/lib/HomePage.svelte'), 'utf8');
const loader = /class="example-load"\s*onclick=\{\(\) => \{([\s\S]*?)\}\}/.exec(home);
assert.ok(loader, 'HomePage.svelte has no example button');
assert.match(loader[1], /\bconvCi = false;/);

// 6. Only the deploy job may publish, and the build job, which runs
// third-party code, keeps no checkout credential.
const workflow = readFileSync(join(siteRoot, '.github/workflows/deploy.yml'), 'utf8');
const [buildPart, deployPart] = workflow.split(/^  deploy:$/m);
assert.doesNotMatch(buildPart, /(pages|id-token): write/);
assert.match(deployPart, /^    permissions:\n      pages: write\n      id-token: write$/m);
const checkouts = buildPart.split(/^      - /m).filter((step) => step.includes('actions/checkout@'));
assert.equal(checkouts.length, 2);
for (const step of checkouts) assert.match(step, /persist-credentials: false/);

console.log(
	`ucum-eval conformance passed: ${validation.length} validation, ${display.length} display, ${conversion.length} conversion cases + edge checks`
);
