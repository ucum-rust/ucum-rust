// Generate the site's data from the ucum-rust crate itself (spec/09 rule 3):
//
//   src/lib/generated/units.json     — `ucum table --json`: every prefix and unit
//   src/lib/generated/examples.json  — display names, canonical forms, and
//                                      conversions for the home page examples
//   src/lib/generated/locales.json   — each locale's hero text, from the
//                                      crate repo's locales/<code>/index.md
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

import {
	copyFileSync,
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	writeFileSync
} from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildUcum } from './ucum-binary.js';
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

const executable = buildUcum(root);

/**
 * Run the crate's `ucum` binary. `out` is stdout on success; on failure it
 * is stderr without the "error: " prefix, or stdout when stderr is empty
 * (`ucum validate` reports invalid expressions on stdout).
 */
function ucum(...args) {
	const result = spawnSync(executable, args, {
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

// Locales (spec/locale/index.md): each locales/<code>/ holds index.md, a
// README.md symlink to it, and a .locale-peer-id shared by every locale's
// copy. The hero is the index.md's H1 (headline), first paragraph
// (sub-headline), and second paragraph (introduction).
const escapeHtml = (text) =>
	text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** Inline Markdown (code, bold, links) to HTML, for authored hero text. */
const inlineHtml = (markdown) =>
	markdown
		.split(/(`[^`]*`)/)
		.map((part) =>
			part.startsWith('`') && part.endsWith('`') && part.length > 1
				? `<code>${escapeHtml(part.slice(1, -1))}</code>`
				: escapeHtml(part)
						.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
						.replace(/\[([^\]]+)\]\((https:\/\/[^)\s]+)\)/g, '<a href="$2">$1</a>')
		)
		.join('');

const localesDir = join(root, 'locales');
const peerIds = new Set();
const locales = readdirSync(localesDir, { withFileTypes: true })
	.filter((entry) => entry.isDirectory())
	.map((entry) => entry.name)
	.sort()
	.map((code) => {
		const dir = join(localesDir, code);
		const readme = join(dir, 'README.md');
		if (!lstatSync(readme).isSymbolicLink() || readlinkSync(readme) !== 'index.md') {
			throw new Error(`locales/${code}/README.md must be a symlink to index.md`);
		}
		const peerId = readFileSync(join(dir, '.locale-peer-id'), 'utf8');
		if (!/^[0-9a-f]{32}\n$/.test(peerId)) throw new Error(`locales/${code}/.locale-peer-id is malformed`);
		peerIds.add(peerId);
		const blocks = readFileSync(join(dir, 'index.md'), 'utf8')
			.split(/\n\s*\n/)
			.map((block) => block.trim().replace(/\s*\n\s*/g, ' '));
		const [h1, subheadline, intro] = blocks;
		if (!h1?.startsWith('# ') || !subheadline || !intro) {
			throw new Error(`locales/${code}/index.md must start with an H1 and two paragraphs`);
		}
		return {
			code,
			headline: h1.slice(2),
			subheadline,
			introHtml: inlineHtml(intro)
		};
	});
if (peerIds.size !== 1) throw new Error('every locale index.md must share one .locale-peer-id');

mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, 'locales.json'), JSON.stringify(locales, null, '\t') + '\n');
writeFileSync(join(outDir, 'units.json'), JSON.stringify(units, null, '\t') + '\n');
writeFileSync(
	join(outDir, 'examples.json'),
	JSON.stringify({ expressions, conversions, invalid }, null, '\t') + '\n'
);
const staticDir = join(siteRoot, 'static');
mkdirSync(staticDir, { recursive: true });
for (const file of ['llms.txt', 'llms.json']) {
	const src = join(root, file);
	if (existsSync(src)) copyFileSync(src, join(staticDir, file));
}
console.log(
	`wrote ${units.units.length} units, ${units.prefixes.length} prefixes, ${locales.length} locales, and examples to ${outDir}`
);
