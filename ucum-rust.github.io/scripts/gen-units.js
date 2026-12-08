// Generate the site's data from the ucum-rust crate itself (spec/09 rule 3):
//
//   src/lib/generated/units.json     — `ucum table --json`: every prefix and unit
//   src/lib/generated/examples.json  — display names, canonical forms, and
//                                      conversions for the home page examples
//
// so the site shows what the crate computes rather than a hand-kept copy.
//
//   node scripts/gen-units.js [path-to-ucum-rust]   (default: .. or .monorepo)
//
// This directory is a git subtree of the ucum-rust repository, so locally the
// crate is the parent directory. In CI the pages repo has only this
// directory, and the deploy workflow checks the public crate out into
// `.monorepo`. Requires cargo; cargo runs in the crate's directory so its
// rust-toolchain.toml applies.

import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const siteRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const defaultRoot = existsSync(join(siteRoot, '..', 'Cargo.toml'))
	? join(siteRoot, '..')
	: join(siteRoot, '.monorepo');
const root = process.argv[2] ?? defaultRoot;
const outDir = join(siteRoot, 'src/lib/generated');

if (!existsSync(join(root, 'Cargo.toml'))) {
	throw new Error(`no Cargo.toml in ${root}; pass the path to the ucum-rust crate`);
}

/**
 * Run the crate's `ucum` binary. `out` is stdout on success; on failure it
 * is stderr without the "error: " prefix, or stdout when stderr is empty
 * (`ucum validate` reports invalid expressions on stdout).
 */
function ucum(...args) {
	const result = spawnSync('cargo', ['run', '--quiet', '--bin', 'ucum', '--', ...args], {
		cwd: root,
		encoding: 'utf8'
	});
	if (result.error) throw result.error;
	if (result.status === 2) throw new Error(`ucum ${args.join(' ')}: ${result.stderr}`);
	const stderr = result.stderr.trim().replace(/^error: /, '');
	return {
		ok: result.status === 0,
		out: result.status === 0 || stderr === '' ? result.stdout.trim() : stderr
	};
}

const table = ucum('table', '--json');
if (!table.ok) throw new Error(`ucum table --json failed: ${table.out}`);
const units = JSON.parse(table.out);

// Expressions people meet in practice, with what UCUM makes of them.
const expressions = [
	'mg/dL',
	'mmol/L',
	'10*3/uL',
	'{RBC}/uL',
	'mm[Hg]',
	'kg/m2',
	'/min',
	'[in_i]',
	'[lb_av]',
	'Cel',
	'[iU]/L',
	'mg/(24.h)'
].map((expression) => {
	const canonical = ucum('canonical', expression);
	return {
		expression,
		display: ucum('display', expression).out,
		canonical: canonical.ok ? canonical.out : null,
		note: canonical.ok ? null : canonical.out
	};
});

const conversions = [
	['1', '[in_i]', 'cm'],
	['36', 'km/h', 'm/s'],
	['120', 'mm[Hg]', 'kPa'],
	['100', 'mg/dL', 'g/L'],
	['37', 'Cel', '[degF]'],
	['7.4', '[pH]', 'nmol/L'],
	['60', 'dB[SPL]', 'Pa'],
	['5', '[IU]/mL', '[iU]/L'],
	['5.5', 'mmol/L', 'mg/dL']
].map(([value, from, to]) => {
	const result = ucum('convert', value, from, to);
	return { value, from, to, ok: result.ok, result: result.out };
});

const invalid = ['mg/12h', 'k[in_i]', 'mg//dL', '{a}{b}', 'mL/min/1.73m2', 'mcg'].map((expression) => {
	const { ok, out } = ucum('validate', expression);
	if (ok) throw new Error(`expected ${expression} to be invalid`);
	// "invalid <TAB> expression <TAB> invalid unit "...": reason" -> reason
	const message = out.split('\t').slice(2).join('\t');
	return { expression, error: message.replace(/^invalid unit "[^"]*": /, '') };
});

mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, 'units.json'), JSON.stringify(units, null, '\t') + '\n');
writeFileSync(
	join(outDir, 'examples.json'),
	JSON.stringify({ expressions, conversions, invalid }, null, '\t') + '\n'
);
console.log(
	`wrote ${units.units.length} units, ${units.prefixes.length} prefixes, and examples to ${outDir}`
);
