// Differential test for `#lib/ucum-eval.js`: the website's evaluator must agree
// with the ucum-rust crate on random expressions, which `ucum fake` generates.
//
//   node scripts/test-parity.ts [path-to-ucum-rust]   (default: .. or .monorepo)

import assert from 'node:assert/strict';
import { buildUcum, commandOutput } from './ucum-binary.js';
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createEvaluator } from '../src/lib/ucum-eval.ts';
import type { Table } from '../src/lib/units.ts';

const failed = { status: 1, stdout: '', stderr: 'error: invalid' };
assert.throws(() => commandOutput(failed, ['display', 'm']), /exit 1/);
assert.throws(() => commandOutput({ ...failed, status: 2 }, ['validate'], 1), /exit 2/);
assert.throws(() => commandOutput({ ...failed, status: null, signal: 'SIGTERM' }, ['validate'], 1), /SIGTERM/);
assert.equal(commandOutput(failed, ['canonical', 'Cel'], 1), 'invalid');

const COUNT = 2000;
const SEED = 1;

const siteRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const defaultRoot = existsSync(join(siteRoot, '..', 'Cargo.toml'))
	? join(siteRoot, '..')
	: join(siteRoot, '.monorepo');
const root = process.argv[2] ?? defaultRoot;

const table = JSON.parse(
	readFileSync(join(siteRoot, 'src/lib/generated/units.json'), 'utf8')
) as Table;
const ucum = createEvaluator(table);
const executable = buildUcum(root);

function fake<T>(...args: string[]): T[] {
	const command = ['fake', ...args];
	const options = ['--json', '-n', String(COUNT), '--seed', String(SEED)];
	const result = spawnSync(executable, [...command, ...options], {
		cwd: root,
		encoding: 'utf8',
		maxBuffer: 64 * 1024 * 1024
	});
	if (result.error) throw result.error;
	assert.equal(result.status, 0, result.stderr);
	const items = result.stdout
		.trim()
		.split('\n')
		.map((line) => JSON.parse(line) as T);
	assert.equal(items.length, COUNT);
	return items;
}

const sqrt = '[m/s2/Hz^(1/2)]';
// Check the exact freezing point before applying any numerical tolerance.
const freezing = [[0, 'Cel'], [32, '[degF]'], [0, '[degRe]'], [16, '2.[degF]'], [273.15, 'K']] as const;
for (const [x, from] of freezing) {
	for (const [y, to] of freezing) {
		const rust = spawnSync(executable, ['convert', String(x), from, to], { encoding: 'utf8' });
		assert.equal(commandOutput(rust, [from, to]), String(y));
		assert.equal(ucum.convert(x, from, to).value, y, `${from} -> ${to}`);
	}
}
for (const [zero, unit] of [[-273.15, 'Cel'], [-459.67, '[degF]'], [-218.52, '[degRe]']] as const) {
	assert.equal(ucum.convert(0, 'K', unit).value, zero);
	assert.equal(ucum.convert(zero, unit, 'K').value, 0);
}
// The two formulas must meet in order, even one floating-point step apart.
const temperatures = [
	['[degF]', -459.67, -213.835],
	['K', 0, 136.575],
	['Cel', -273.15, -136.575],
	['[degRe]', -218.52, -109.26],
	['2.[degF]', -229.835, -106.9175]
] as const;
for (const [from, zero, mid] of temperatures) {
	for (const [to, targetZero, targetMid] of temperatures) {
		for (const [x, y] of [[mid, targetMid], [zero, targetZero]]) {
			const step = x === 0 ? Number.MIN_VALUE : 2 ** (Math.floor(Math.log2(Math.abs(x))) - 52);
			const [below, at, above] = [x - step, x, x + step].map(v => ucum.convert(v, from, to).value!);
			assert.ok(below <= at && at <= above, `${from} -> ${to}: ${below}, ${at}, ${above}`);
			assert.equal(at, y, `${x} ${from} -> ${to}`);
		}
	}
}
// The combined scale used above the midpoint can round differently from
// the offset calculation below it, for example from [degRe] to 9.Cel.
for (const [from, mid, to] of [['[degRe]', -109.26, 'Cel'], ['Cel', -136.575, '[degRe]']] as const) {
	for (let a = 1; a <= 30; a++) {
		const x = mid / a;
		const step = 2 ** (Math.floor(Math.log2(Math.abs(x))) - 52);
		for (let b = 1; b <= 30; b++) {
			const source = `${a}.${from}`;
			const target = `${b}.${to}`;
			const results = [-2, -1, 0, 1, 2].map(i => ucum.convert(x + i * step, source, target).value!);
			assert.ok(results.every((v, i) => i === 0 || v >= results[i - 1]), `${source} -> ${target}: ${results}`);
		}
	}
}
for (const delta of [-(2 ** -44), 2 ** -44]) {
	assert.equal(ucum.convert(273.15 + delta, 'K', '[degRe]').value, delta * 0.8);
}
for (const delta of [-(2 ** -48), 2 ** -47]) {
	assert.equal(ucum.convert(32 + delta, '[degF]', 'Cel').value, delta * (5 / 9));
	assert.equal(ucum.convert(32 + delta, '[degF]', '[degRe]').value, delta * (4 / 9));
}
// Extreme but representable values need relative checks even close to zero.
for (const [x, from, to, expected] of [
	[1, '10*-330.999999999999.999999999999', '1', 9.99999999998e-307],
	[1, '10*330/[pi]60', '1', 1.48254415983718e300],
	[1e-15, 'Cel', 'Cel', 1e-15],
	[1e-15, 'Cel', 'fCel', 1],
	[330, '[pH]', '10*-330.mol/l', 1],
	[1, '10*-330.mol/l', '[pH]', 330],
	[310, 'B[W]', 'B[kW]', 307],
	[400, 'B', 'B', 400],
	[400, 'B', 'Np', 400 * Math.LN10],
	[1, '10*-400.B', '10*-400.Np', Math.LN10],
	[1, '10*-2147483648.B', '10*-2147483648.Np', Math.LN10],
	[1, '10*400.B', '10*400.Np', Math.LN10],
	[1, '10*400.B[W]', '10*400.B[kW]', 1],
	[Number.MIN_VALUE, '10*324.m', 'm', 4.940656458412465],
	[-Number.MIN_VALUE, '10*324.m', 'm', -4.940656458412465],
	[Number.MIN_VALUE, 'rad', '%[slope]', Number.MIN_VALUE * 100],
	[1e-100, '10*-300.rad', '10*-300.%[slope]', 1e-98],
	[-1e-100, '10*-300.%[slope]', '10*-300.rad', -1e-102],
	[1, '10*-2147483648.rad', '10*-2147483648.%[slope]', 100],
	[1, '10*-2147483648.%[slope]', '10*-2147483648.rad', 0.01],
	[1e-20, "10*-300.[p'diop]", '10*-300.rad', 1e-22],
	[-1e-20, '10*-300.rad', "10*-300.[p'diop]", -1e-18],
	[1.1e308, 'K', '10.[degF]', 1.98e307],
	[-1.6e308, '[degRe]', '10.K', -2e307],
	[1.6e308, '[degRe]', '10.[degF]', 3.6e307],
	[1.1e308, 'Cel', '10.[degF]', 1.98e307],
	[1e-15, 'Cel', '[degRe]', 8e-16],
	[-1e-15, '[degRe]', 'Cel', -1.25e-15],
	[1, '10*-400.Cel', '10*-400.[degRe]', 0.8],
	[1, '10*-2147483648.Cel', '10*-2147483648.[degRe]', 0.8],
	[-1, '10*400.[degRe]', '10*400.Cel', -1.25],
	[1e-200, sqrt, '10*-300.m2/s3', 1e-100],
	[1e200, sqrt, '10*300.m2/s3', 1e100],
	[1e-100, '10*-300.m2/s3', sqrt, 1e-200],
	[1e100, '10*300.m2/s3', sqrt, 1e200],
	[4e-101, '10*-301.m2/s3', sqrt, 2e-201],
	[2, '10*-200.[m/s2/Hz^(1/2)]', '10*-400.m2/s3', 4]
] as const) {
	const rust = spawnSync(executable, ['convert', String(x), from, to], { encoding: 'utf8' });
	assert.equal(rust.status, 0, rust.stderr);
	const site = ucum.convert(x, from, to);
	assert.ok(site.ok, site.error);
	for (const result of [Number(rust.stdout), site.value!]) {
		assert.ok(Math.abs(result / expected - 1) < 1e-12, `${x} ${from} -> ${to}: ${result}`);
	}
}
assert.equal(ucum.convert(-1e-100, '10*-300.m2/s3', sqrt).ok, false);
assert.equal(ucum.convert(-1e-100, '10*-300.[m/s2/Hz^(1/2)]', 'm2/s3').ok, false);
assert.equal(ucum.convert(-1, sqrt, sqrt).ok, false);
assert.equal(ucum.convert(1.6e308, 'K', '[degF]').ok, false);
assert.equal(ucum.convert(1.6e308, '[degRe]', 'K').ok, false);
assert.equal(ucum.convert(1.6e308, 'rad', '%[slope]').ok, false);

// The two round differently in the last digits, so compare with a tolerance.
// Keep the comparison relative even for tiny results. Allow an absolute
// tolerance only for exact cancellation at a temperature offset.
function agrees(actual: number, expected: number, from: string, to: string) {
	const offset = expected === 0 && [from, to].some((u) => ['Cel', '[degF]', '[degRe]'].includes(u));
	const tolerance = offset ? 1e-13 : 1e-11 * Math.abs(expected);
	return Math.abs(actual - expected) <= tolerance;
}
assert.equal(agrees(0, 6e-27, '[e]', 'Y[e]'), false);
assert.equal(agrees(1e-14, 0, 'K', 'Cel'), true);
for (const c of fake<{ value: number; from: string; to: string; result: number }>(
	'conversion',
	'--special',
	'0.3'
)) {
	const res = ucum.convert(c.value, c.from, c.to);
	const label = `${c.value} ${c.from} -> ${c.to}`;
	assert.equal(res.ok, true, `${label}: ${res.error ?? ''}`);
	assert.ok(
		agrees(res.value!, c.result, c.from, c.to),
		`${label}: site ${res.value}, crate ${c.result}`
	);
}

for (const { expression } of fake<{ expression: string }>('expression', '--special', '0.1')) {
	const res = ucum.validate(expression);
	assert.equal(res.ok, true, `${expression}: ${res.error ?? ''}`);
}

for (const { expression } of fake<{ expression: string }>('invalid')) {
	assert.equal(ucum.validate(expression).ok, false, `${expression} should be invalid`);
}

console.log(`ucum-eval agrees with the crate on ${COUNT} conversions, valid, and invalid expressions`);
