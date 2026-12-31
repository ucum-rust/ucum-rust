// Client-side UCUM parser, evaluator, formatter, and converter matching the
// `ucum-core` crate's semantics (`ucum-core/src/parser.rs`, `ucum-core/src/semantics.rs`,
// `ucum-core/src/special.rs`, `ucum-core/src/registry.rs`, `ucum-core/src/display.rs`), operating over the
// generated `units.json` table with zero external dependencies.

import type { Prefix, Table, Unit } from './units.js';

export const MAX_DEPTH = 64;
const EXACT_POWER = 22;
const I32_MIN = -2147483648;
const I32_MAX = 2147483647;

export type CaseMode = 'sensitive' | 'insensitive';

type ComponentNode =
	| {
			kind: 'unit';
			prefix: string | null;
			atom: string;
			exponent: number | null;
			annotation: string | null;
	  }
	| { kind: 'number'; digits: string; annotation: string | null }
	| { kind: 'annotation'; text: string }
	| { kind: 'group'; term: TermNode; annotation: string | null };

interface TermNode {
	first: ComponentNode;
	rest: Array<['.' | '/', ComponentNode]>;
}

interface ExpressionNode {
	leadingSlash: boolean;
	term: TermNode;
}

class UcumEvalError extends Error {
	readonly kind:
		| 'parse'
		| 'zero-factor'
		| 'special'
		| 'not-commensurable'
		| 'overflow'
		| 'non-finite'
		| 'invalid-number';

	constructor(
		kind:
			| 'parse'
			| 'zero-factor'
			| 'special'
			| 'not-commensurable'
			| 'overflow'
			| 'non-finite'
			| 'invalid-number',
		message: string
	) {
		super(message);
		this.kind = kind;
	}
}

// Rust's `{:?}` of a string or a character, which the crate's error messages
// (`ucum-core/src/error.rs`) use to quote input.
function rustQuote(text: string, quote: '"' | "'" = '"'): string {
	const named: Record<string, string> = { '\0': '\\0', '\t': '\\t', '\n': '\\n', '\r': '\\r' };
	let out = '';
	// By code point, so that an emoji stays one character.
	for (const c of text) {
		if (c === quote || c === '\\') out += `\\${c}`;
		else if (Object.hasOwn(named, c)) out += named[c];
		else if (c !== ' ' && /[\p{C}\p{Z}\p{Grapheme_Extend}]/u.test(c)) out += `\\u{${c.codePointAt(0)!.toString(16)}}`;
		else out += c;
	}
	return `${quote}${out}${quote}`;
}

// Rust's `{}` of an `f64`: the shortest digits, never in exponent notation.
function rustNumber(x: number): string {
	if (Object.is(x, -0)) return '-0';
	const match = /^(-?)(\d)(?:\.(\d+))?e([+-]\d+)$/.exec(String(x));
	if (!match) return String(x);
	const [, sign, first, rest = '', exponent] = match;
	const digits = first + rest;
	const point = 1 + Number(exponent);
	return point <= 0
		? `${sign}0.${'0'.repeat(-point)}${digits}`
		: sign + digits + '0'.repeat(point - digits.length);
}

function checkedI32(n: number): number {
	if (!Number.isSafeInteger(n) || n < I32_MIN || n > I32_MAX) {
		throw new UcumEvalError('overflow', 'an exponent is out of range');
	}
	return n;
}

interface Magnitude {
	mantissa: number;
	exponent: number;
}

const MAG_ONE: Magnitude = { mantissa: 1, exponent: 0 };

function isZeroFloat(x: number): boolean {
	return x === 0;
}

function isOneFloat(x: number): boolean {
	return x === 1;
}

function splitScientific(x: number): [number, number] | null {
	if (!Number.isFinite(x) || x === 0) return null;
	// Preserve the significand when a subnormal is scaled back into normal range.
	const text = Math.abs(x) < 2 ** -1022 ? x.toExponential(16) : x.toExponential();
	const eIdx = text.indexOf('e');
	if (eIdx === -1) return null;
	const m = Number(text.slice(0, eIdx));
	const e = Number(text.slice(eIdx + 1));
	if (!Number.isFinite(m) || !Number.isInteger(e)) return null;
	return [m, e];
}

function normalizeMagnitude(mantissa: number, exponent: number): Magnitude {
	if (
		!Number.isFinite(mantissa) ||
		isZeroFloat(mantissa) ||
		(Math.abs(mantissa) >= 1e-100 && Math.abs(mantissa) < 1e100)
	) {
		return { mantissa, exponent };
	}
	const split = splitScientific(mantissa);
	if (!split) throw new UcumEvalError('overflow', 'an exponent is out of range');
	return { mantissa: split[0], exponent: checkedI32(exponent + split[1]) };
}

function magnitudeFromNumber(value: number): Magnitude {
	if (
		Number.isFinite(value) &&
		!isZeroFloat(value) &&
		!(Math.abs(value) >= 1e-100 && Math.abs(value) < 1e100)
	) {
		const split = splitScientific(value);
		if (split) return { mantissa: split[0], exponent: split[1] };
	}
	return { mantissa: value, exponent: 0 };
}

function magnitudeFromDecimal(raw: string): Magnitude {
	const text = raw.trim();
	const eMatch = /[eE]/.exec(text);
	const mantissaRaw = eMatch ? text.slice(0, eMatch.index) : text;
	const expRaw = eMatch ? text.slice(eMatch.index + 1) : '0';
	const expParsed = /^[+-]?\d+$/.test(expRaw) ? Number(expRaw) : NaN;
	const mantissaText = mantissaRaw.startsWith('+') ? mantissaRaw.slice(1) : mantissaRaw;
	const dotIdx = mantissaText.indexOf('.');
	const intPart = dotIdx === -1 ? mantissaText : mantissaText.slice(0, dotIdx);
	const fracPart = dotIdx === -1 ? '' : mantissaText.slice(dotIdx + 1);
	const digits = intPart + fracPart;
	if (
		Number.isSafeInteger(expParsed) &&
		expParsed >= I32_MIN &&
		expParsed <= I32_MAX &&
		digits.length > 0 &&
		/^\d+$/.test(digits)
	) {
		const coefficient = digits.replace(/0+$/, '');
		const sig = coefficient.replace(/^0+/, '');
		if (sig.length === 0) {
			return { mantissa: 0, exponent: 0 };
		}
		const zeros = digits.length - coefficient.length;
		const places = fracPart.length;
		const baseExp = expParsed + zeros - places;
		if (baseExp >= I32_MIN && baseExp <= I32_MAX) {
			if (sig.length <= 15) {
				return { mantissa: Number(sig), exponent: baseExp };
			}
			const mantissa = Number(`${sig[0]}.${sig.slice(1)}`);
			const exp = baseExp + sig.length - 1;
			if (exp >= I32_MIN && exp <= I32_MAX) {
				return { mantissa, exponent: exp };
			}
		}
	}
	return magnitudeFromNumber(Number(text));
}

function magnitudeToF64(m: Magnitude): number {
	const { mantissa, exponent } = m;
	if (exponent === 0 || !Number.isFinite(mantissa) || isZeroFloat(mantissa)) {
		return mantissa;
	}
	if (exponent >= 1 && exponent <= EXACT_POWER) {
		return mantissa * 10 ** exponent;
	}
	if (exponent >= -EXACT_POWER && exponent < 0) {
		return mantissa / 10 ** -exponent;
	}
	// A large or small mantissa already prints with an exponent.
	const [digits, power] = mantissa.toExponential().split('e');
	return Number(`${digits}e${Number(power) + exponent}`);
}

function mulMagnitude(a: Magnitude, b: Magnitude): Magnitude {
	const exponent = checkedI32(a.exponent + b.exponent);
	const prod = a.mantissa * b.mantissa;
	if (
		isZeroFloat(a.mantissa) ||
		isZeroFloat(b.mantissa) ||
		!Number.isFinite(a.mantissa) ||
		!Number.isFinite(b.mantissa) ||
		(Number.isFinite(prod) && Math.abs(prod) >= 1e-100 && Math.abs(prod) < 1e100)
	) {
		return { mantissa: prod, exponent };
	}
	const na = normalizeMagnitude(a.mantissa, 0);
	const nb = normalizeMagnitude(b.mantissa, 0);
	return normalizeMagnitude(na.mantissa * nb.mantissa, checkedI32(exponent + na.exponent + nb.exponent));
}

function divMagnitude(a: Magnitude, b: Magnitude): Magnitude {
	const exponent = checkedI32(a.exponent - b.exponent);
	if (isZeroFloat(b.mantissa)) {
		return { mantissa: NaN, exponent };
	}
	const quot = a.mantissa / b.mantissa;
	if (
		isZeroFloat(a.mantissa) ||
		!Number.isFinite(a.mantissa) ||
		!Number.isFinite(b.mantissa) ||
		(Number.isFinite(quot) && Math.abs(quot) >= 1e-100 && Math.abs(quot) < 1e100)
	) {
		return { mantissa: quot, exponent };
	}
	const na = normalizeMagnitude(a.mantissa, 0);
	const nb = normalizeMagnitude(b.mantissa, 0);
	return normalizeMagnitude(na.mantissa / nb.mantissa, checkedI32(exponent + na.exponent - nb.exponent));
}

function powiMagnitude(baseIn: Magnitude, n: number): Magnitude {
	if (n === 0) return MAG_ONE;
	if (isZeroFloat(baseIn.mantissa)) {
		return { mantissa: n < 0 ? NaN : 0, exponent: 0 };
	}
	if (isOneFloat(baseIn.mantissa)) {
		return { mantissa: 1, exponent: checkedI32(baseIn.exponent * n) };
	}
	if (n >= -16 && n <= 16) {
		const pow = baseIn.mantissa ** n;
		if (Number.isFinite(pow) && Math.abs(pow) >= 1e-100 && Math.abs(pow) < 1e100) {
			return { mantissa: pow, exponent: checkedI32(baseIn.exponent * n) };
		}
	}
	let base = n < 0 ? divMagnitude(MAG_ONE, baseIn) : baseIn;
	let exp = Math.abs(n);
	let acc = MAG_ONE;
	while (exp > 0) {
		if ((exp & 1) === 1) {
			acc = mulMagnitude(acc, base);
		}
		exp = Math.floor(exp / 2);
		if (exp > 0) {
			base = mulMagnitude(base, base);
		}
	}
	return acc;
}

function scaleParts(mantissa: number, exp: number): number {
	if (exp > 400) return Math.sign(mantissa) * Infinity;
	if (exp < -400) return Math.sign(mantissa) * 0;
	return magnitudeToF64({ mantissa, exponent: exp });
}

function scaleMagnitude(m: Magnitude, value: number): number {
	if (
		!Number.isFinite(value) ||
		isZeroFloat(value) ||
		!Number.isFinite(m.mantissa) ||
		isZeroFloat(m.mantissa) ||
		m.exponent === 0
	) {
		return value * m.mantissa;
	}
	const prod = value * m.mantissa;
	if (Number.isFinite(prod) && Math.abs(prod) >= 1e-100 && Math.abs(prod) < 1e100) {
		return magnitudeToF64({ mantissa: prod, exponent: m.exponent });
	}
	const sv = splitScientific(value);
	const sm = splitScientific(m.mantissa);
	if (!sv || !sm) return prod;
	return scaleParts(sv[0] * sm[0], m.exponent + sv[1] + sm[1]);
}

function logFactor(name: string): number | undefined {
	switch (name) {
		case 'hpX':
		case 'pH': return -1;
		case 'hpC': return -2;
		case 'hpM': return -3;
		case 'hpQ': return -Math.log10(50000);
		case 'ln': return Math.LOG10E;
		case 'lg': return 1;
		case 'lgTimes2': return 0.5;
		case 'ld': return Math.LOG10E * Math.LN2;
	}
}

function logMagnitude(m: Magnitude): number {
	return Math.log10(m.mantissa) + m.exponent;
}

function isNormal(x: number): boolean {
	return Number.isFinite(x) && Math.abs(x) >= 2 ** -1022;
}

function specialToCanonical(name: string, x: number, u: number): number {
	if (!Number.isFinite(x) || !Number.isFinite(u) || u <= 0) return NaN;
	switch (name) {
		case 'Cel':
			return (x + 273.15) * u;
		case 'degF':
			return (x + 459.67) * u;
		case 'degRe':
			return (x + 218.52) * u;
		case 'tanTimes100':
		case '100tan':
			return Math.atan(x / 100);
		case 'hpX':
			return 10 ** -x * u;
		case 'hpC':
			return 100 ** -x * u;
		case 'hpM':
			return 1000 ** -x * u;
		case 'hpQ':
			return 50000 ** -x * u;
		case 'pH':
			return 10 ** -x * u;
		case 'ln':
			return Math.exp(x) * u;
		case 'lg':
			return 10 ** x * u;
		case 'lgTimes2':
			return 10 ** (x / 2) * u;
		case 'sqrt':
			return x < 0 ? NaN : x * x * u;
		case 'ld':
			return 2 ** x * u;
		default:
			return NaN;
	}
}

function specialFromCanonical(name: string, c: number, u: number): number {
	if (!Number.isFinite(c) || !Number.isFinite(u) || u <= 0) return NaN;
	const r = c / u;
	switch (name) {
		case 'Cel':
			return r - 273.15;
		case 'degF':
			return r - 459.67;
		case 'degRe':
			return r - 218.52;
		case 'tanTimes100':
		case '100tan':
			return Math.abs(c) >= Math.PI / 2 ? NaN : Math.tan(c) * 100;
		case 'hpX':
			return -Math.log10(r);
		case 'hpC':
			return -Math.log10(r) / 2;
		case 'hpM':
			return -Math.log10(r) / 3;
		case 'hpQ':
			return -Math.log(r) / Math.log(50000);
		case 'pH':
			return -Math.log10(r);
		case 'ln':
			return Math.log(r);
		case 'lg':
			return Math.log10(r);
		case 'lgTimes2':
			return 2 * Math.log10(r);
		case 'sqrt':
			return Math.sqrt(r);
		case 'ld':
			return Math.log2(r);
		default:
			return NaN;
	}
}

type Dims = Map<string, number>;

interface EvalValue {
	magnitude: Magnitude;
	dims: Dims;
	special: { name: string; properMagnitude: Magnitude } | null;
}

function temperatureReference(special: EvalValue['special']): Magnitude | undefined {
	if (!special) return MAG_ONE;
	if (['Cel', 'degF', 'degRe'].includes(special.name)) return special.properMagnitude;
}

// Proper units are already scaled to kelvins. Custom references use the
// general special-function route.
function standardTemperature(special: EvalValue['special']) {
	if (!special) return { degrees: 5, freezing: 273.15, absoluteZero: 0 };
	let degrees: number; // per five kelvins
	switch (special.name) {
		case 'Cel': degrees = 5; break;
		case 'degF': degrees = 9; break;
		case 'degRe': degrees = 4; break;
		default: return;
	}
	if (magnitudeToF64(special.properMagnitude) !== 5 / degrees) return;
	return {
		degrees,
		freezing: special.name === 'degF' ? 32 : 0,
		absoluteZero: specialFromCanonical(special.name, 0, 1)
	};
}

// Follow ucum-core's Route (spec/05 rule 2). Avoid a canonical intermediate
// when the functions cancel or its magnitude would exceed the number range.
function convertScales(value: number, source: EvalValue, target: EvalValue): number {
	const a = source.special;
	const b = target.special;
	if (
		(!a && !b) ||
		(a && b && a.name === b.name &&
			a.properMagnitude.mantissa === b.properMagnitude.mantissa &&
			a.properMagnitude.exponent === b.properMagnitude.exponent)
	) {
		if (a?.name === 'sqrt' && value < 0) return NaN;
		return scaleMagnitude(divMagnitude(source.magnitude, target.magnitude), value);
	}
	// Keep the scale outside the square or root until the final rounding.
	if (a?.name === 'sqrt' && !b) {
		if (value < 0) return NaN;
		const scale = divMagnitude(mulMagnitude(source.magnitude, a.properMagnitude), target.magnitude);
		const x = magnitudeFromNumber(value);
		return magnitudeToF64(mulMagnitude(mulMagnitude(scale, source.magnitude), mulMagnitude(x, x)));
	}
	if (!a && b?.name === 'sqrt') {
		if (value < 0) return NaN;
		const m = divMagnitude(source.magnitude, b.properMagnitude);
		const root = {
			mantissa: Math.sqrt(m.mantissa * (m.exponent % 2 === 0 ? 1 : 10)),
			exponent: Math.floor(m.exponent / 2)
		};
		return scaleMagnitude(divMagnitude(root, target.magnitude), Math.sqrt(value));
	}
	const scaled = scaleMagnitude(source.magnitude, value);
	const from = standardTemperature(a);
	const to = standardTemperature(b);
	if (from && to) {
		const midpoint = (from.absoluteZero + from.freezing) / 2;
		// Combine the scales before taking the inverse, which can overflow
		// for a target with the minimum exponent.
		const sharedZero = from.freezing === 0 && to.freezing === 0;
		const tinyTarget = sharedZero && magnitudeToF64(target.magnitude) === 0;
		if (sharedZero && (scaled > midpoint || !Number.isFinite(scaled) || tinyTarget)) {
			const ratio = divMagnitude(source.magnitude, target.magnitude);
			const result = scaleMagnitude(mulMagnitude(ratio, magnitudeFromNumber(to.degrees / from.degrees)), value);
			// Combining scales must not round the upper branch below the midpoint.
			if (!tinyTarget && Number.isFinite(scaled) && scaled < 0) {
				return Math.max(result, scaleMagnitude(divMagnitude(MAG_ONE, target.magnitude), to.absoluteZero / 2));
			}
			return result;
		}
		const inverse = divMagnitude(MAG_ONE, target.magnitude);
		// Both formulas can round past a neighbor at the midpoint.
		if (scaled === midpoint) return scaleMagnitude(inverse, (to.absoluteZero + to.freezing) / 2);
		const origin = scaled < midpoint ? 'absoluteZero' : 'freezing';
		const delta = scaled - from[origin];
		const relative = from.degrees >= to.degrees
			? delta * (to.degrees / from.degrees)
			: delta / (from.degrees / to.degrees);
		if (Number.isFinite(relative)) return scaleMagnitude(inverse, relative + to[origin]);
		// At this magnitude the offset is negligible. Apply the target scale first.
		return scaleMagnitude(divMagnitude(inverse, magnitudeFromNumber(from.degrees / to.degrees)), delta);
	}
	const k = a && logFactor(a.name);
	const j = b && logFactor(b.name);
	if (a && b && k && j) {
		const offset = logMagnitude(a.properMagnitude) - logMagnitude(b.properMagnitude);
		const level = (scaled * k + offset) / j;
		if (offset === 0 || !Number.isFinite(level)) {
			const slope = mulMagnitude(divMagnitude(source.magnitude, target.magnitude), magnitudeFromNumber(k / j));
			return scaleMagnitude(slope, value);
		}
		return scaleMagnitude(divMagnitude(MAG_ONE, target.magnitude), level);
	}
	// tan and atan round to their argument at these magnitudes. Combine
	// the scales before the intermediate angle can round to zero, and avoid
	// negating a possible i32::MIN target exponent.
	if (!a || !b) {
		const name = (a ?? b)?.name;
		if (name === 'tanTimes100' || name === '100tan') {
			const factor = magnitudeFromDecimal(a ? '1e-2' : '1e2');
			if (magnitudeToF64(target.magnitude) === 0) {
				const ratio = mulMagnitude(divMagnitude(source.magnitude, target.magnitude), factor);
				return scaleMagnitude(ratio, value);
			}
			if (Math.abs(scaled) < 100 * 2 ** -1022) {
				const diff = source.magnitude.exponent - target.magnitude.exponent;
				if (diff >= I32_MIN && diff <= I32_MAX) {
					const ratio = mulMagnitude(divMagnitude(source.magnitude, target.magnitude), factor);
					return scaleMagnitude(ratio, value);
				}
			}
		}
	}
	const inverse = divMagnitude(MAG_ONE, target.magnitude);
	const c = a ? specialToCanonical(a.name, scaled, magnitudeToF64(a.properMagnitude)) : scaled;
	if (a && k && !b && Number.isFinite(scaled) && (!isNormal(c) || !isNormal(c / magnitudeToF64(a.properMagnitude)))) {
		return 10 ** (scaled * k + (logMagnitude(a.properMagnitude) + logMagnitude(inverse)));
	}
	if (b && j && !a && value > 0 && (!isNormal(c) || !isNormal(c / magnitudeToF64(b.properMagnitude)))) {
		return scaleMagnitude(inverse,
			(Math.log10(value) + (logMagnitude(source.magnitude) - logMagnitude(b.properMagnitude))) / j);
	}
	const result = b ? specialFromCanonical(b.name, c, magnitudeToF64(b.properMagnitude)) : c;
	if (!Number.isFinite(result) && Number.isFinite(scaled)) {
		const u = temperatureReference(a);
		const v = temperatureReference(b);
		if (u && v) {
			const ratio = divMagnitude(u, v);
			const shifted = a ? specialToCanonical(a.name, scaled, 1) : scaled;
			const relative = scaleMagnitude(ratio, shifted);
			if (Number.isFinite(relative)) {
				return scaleMagnitude(inverse, b ? specialFromCanonical(b.name, relative, 1) : relative);
			}
			// The target offset is smaller than the rounding error here.
			return scaleMagnitude(mulMagnitude(ratio, inverse), shifted);
		}
	}
	return scaleMagnitude(inverse, result);
}

function dimsEqual(a: Dims, b: Dims): boolean {
	if (a.size !== b.size) return false;
	for (const [k, v] of a) {
		if (b.get(k) !== v) return false;
	}
	return true;
}

function dimsToString(dims: Dims): string {
	if (dims.size === 0) return '1';
	const entries = [...dims.entries()].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
	return entries.map(([code, exp]) => (exp === 1 ? code : `${code}${exp}`)).join('.');
}

function powerDims(dims: Dims, exponent: number): Dims {
	const out: Dims = new Map();
	if (exponent === 0) return out;
	for (const [k, v] of dims) {
		out.set(k, checkedI32(v * exponent));
	}
	return out;
}

function accumulateDims(into: Dims, from: Dims, divide: boolean): void {
	for (const [k, v] of from) {
		const current = into.get(k) ?? 0;
		const sum = checkedI32(divide ? current - v : current + v);
		if (sum === 0) {
			into.delete(k);
		} else {
			into.set(k, sum);
		}
	}
}

function combineValues(a: EvalValue, b: EvalValue, op: '.' | '/'): EvalValue {
	const divide = op === '/';
	const magnitude = divide ? divMagnitude(a.magnitude, b.magnitude) : mulMagnitude(a.magnitude, b.magnitude);
	if (a.special && b.special) {
		throw new UcumEvalError('special', 'an expression can contain at most one special unit');
	}
	if (!a.special && b.special && divide) {
		throw new UcumEvalError('special', 'a special unit cannot be inverted or divided into');
	}
	if (a.special) {
		if (b.dims.size > 0) {
			throw new UcumEvalError(
				'special',
				'a special unit can only be scaled by a prefix, a number, or a dimensionless unit'
			);
		}
		return { magnitude, dims: new Map(a.dims), special: a.special };
	}
	if (b.special) {
		if (a.dims.size > 0) {
			throw new UcumEvalError(
				'special',
				'a special unit can only be scaled by a prefix, a number, or a dimensionless unit'
			);
		}
		return { magnitude, dims: new Map(b.dims), special: b.special };
	}
	const dims = new Map(a.dims);
	accumulateDims(dims, b.dims, divide);
	return { magnitude, dims, special: null };
}

function isPrintableByte(code: number): boolean {
	return code >= 33 && code <= 126;
}

export function formatNumber(x: number): string {
	if (!Number.isFinite(x)) {
		if (Number.isNaN(x)) return 'NaN';
		return x < 0 ? '-inf' : 'inf';
	}
	if (x === 0) return '0';
	const rounded = x.toExponential(14);
	const eIdx = rounded.indexOf('e');
	if (eIdx !== -1) {
		const exp = Number(rounded.slice(eIdx + 1));
		if (exp < -6 || exp >= 21) {
			const digits = rounded.slice(0, eIdx).replace(/0+$/, '').replace(/\.$/, '');
			return `${digits}e${exp}`;
		}
	}
	return String(Number(rounded));
}

export interface InspectResult {
	ok: boolean;
	normalized?: string;
	displayName?: string;
	canonical?: string | null;
	canonicalUnit?: string | null;
	isDimensionless?: boolean;
	error?: string;
}

export interface ConvertResult {
	ok: boolean;
	value?: number;
	formatted?: string;
	fromDisplay?: string;
	toDisplay?: string;
	error?: string;
}

export function createEvaluator(table: Table) {
	const atomByCs = new Map<string, Unit>();
	const atomByCi = new Map<string, Unit>();
	const prefixByCs = new Map<string, Prefix>();
	for (const unit of table.units) {
		atomByCs.set(unit.code, unit);
		const ci = unit.codeCi.toUpperCase();
		if (!atomByCi.has(ci)) atomByCi.set(ci, unit);
	}
	for (const prefix of table.prefixes) {
		prefixByCs.set(prefix.code, prefix);
	}
	const prefixesCs = [...table.prefixes].sort((a, b) => b.code.length - a.code.length);
	const prefixesCi = [...table.prefixes].sort((a, b) => b.codeCi.length - a.codeCi.length);

	function findAtom(code: string, mode: CaseMode): Unit | undefined {
		return mode === 'sensitive' ? atomByCs.get(code) : atomByCi.get(code.toUpperCase());
	}

	function resolveSymbol(text: string, pos: number, mode: CaseMode): [string | null, string] {
		const exact = findAtom(text, mode);
		if (exact) return [null, exact.code];
		const ordered = mode === 'sensitive' ? prefixesCs : prefixesCi;
		let nonMetric: [string, string] | null = null;
		for (const prefix of ordered) {
			const pCode = mode === 'sensitive' ? prefix.code : prefix.codeCi;
			if (text.length <= pCode.length) continue;
			const head = text.slice(0, pCode.length);
			const matched =
				mode === 'sensitive' ? head === pCode : head.toUpperCase() === pCode.toUpperCase();
			if (!matched) continue;
			const rest = text.slice(pCode.length);
			const atom = findAtom(rest, mode);
			if (atom) {
				if (atom.isMetric) {
					return [prefix.code, atom.code];
				}
				if (!nonMetric) nonMetric = [prefix.code, atom.code];
			}
		}
		if (nonMetric) {
			throw new UcumEvalError(
				'parse',
				`prefix ${rustQuote(nonMetric[0])} at position ${pos} cannot apply to ${rustQuote(nonMetric[1])}, which is not a metric unit`
			);
		}
		throw new UcumEvalError('parse', `unknown unit ${rustQuote(text)} at position ${pos}`);
	}

	// Every parse failure names the whole expression, as `Error::Parse` does.
	function parseExpression(input: string, mode: CaseMode, allowZeroFactor = false): ExpressionNode {
		try {
			return parseSyntax(input, mode, allowZeroFactor);
		} catch (err) {
			if (!(err instanceof UcumEvalError)) throw err;
			throw new UcumEvalError(err.kind, `invalid unit ${rustQuote(input)}: ${err.message}`);
		}
	}

	// Positions are byte offsets in the crate. Everything before an error is
	// ASCII, so string indices are the same numbers.
	function parseSyntax(input: string, mode: CaseMode, allowZeroFactor: boolean): ExpressionNode {
		if (input.length === 0) {
			throw new UcumEvalError('parse', 'the unit expression is empty');
		}
		let pos = 0;
		const peek = (): number | undefined => (pos < input.length ? input.charCodeAt(pos) : undefined);
		const charAt = (idx: number): string => String.fromCodePoint(input.codePointAt(idx) ?? 0xfffd);
		const invalidCharacter = (at: number): UcumEvalError =>
			new UcumEvalError(
				'parse',
				`invalid character ${rustQuote(charAt(at), "'")} at position ${at}: UCUM uses printable ASCII only, with no spaces`
			);
		const unexpected = (): UcumEvalError => {
			const b = peek();
			if (b !== undefined && (!isPrintableByte(b) || b === 125 || b === 93)) {
				return invalidCharacter(pos);
			}
			return new UcumEvalError('parse', `missing '.' or '/' operator at position ${pos}`);
		};

		const parseAnnotation = (): string => {
			const open = pos;
			pos += 1;
			const start = pos;
			while (true) {
				const b = peek();
				if (b === undefined) {
					throw new UcumEvalError('parse', `'{' at position ${open} is never closed`);
				}
				if (b === 125) break; // '}'
				if (b === 123) {
					throw new UcumEvalError(
						'parse',
						`'{' at position ${pos} is inside an annotation; annotations cannot nest`
					);
				}
				if (!isPrintableByte(b)) {
					throw invalidCharacter(pos);
				}
				pos += 1;
			}
			const text = input.slice(start, pos);
			pos += 1;
			return text;
		};

		const optionalAnnotation = (): string | null => (peek() === 123 ? parseAnnotation() : null);

		const readSymbol = (): string => {
			const start = pos;
			while (pos < input.length) {
				const b = input.charCodeAt(pos);
				if (b === 46 || b === 47 || b === 40 || b === 41 || b === 123 || b === 125 || b === 93) {
					break;
				}
				if (b === 91) {
					// '['
					const open = pos;
					const close = input.indexOf(']', open);
					if (close === -1) {
						throw new UcumEvalError('parse', `'[' at position ${open} is never closed`);
					}
					for (let at = open; at < close; at += 1) {
						const c = input.charCodeAt(at);
						if (at > open && c === 91) {
							throw invalidCharacter(at);
						}
						if (!isPrintableByte(c)) {
							throw invalidCharacter(at);
						}
					}
					pos = close + 1;
				} else if (isPrintableByte(b)) {
					pos += 1;
				} else {
					throw invalidCharacter(pos);
				}
			}
			if (pos === start) throw unexpected();
			return input.slice(start, pos);
		};

		const classify = (symbol: string, position: number, annotation: string | null): ComponentNode => {
			if (/^\d+$/.test(symbol)) {
				if (!allowZeroFactor && /^0+$/.test(symbol)) {
					throw new UcumEvalError(
						'zero-factor',
						`zero at position ${position}: a unit factor must be positive`
					);
				}
				return { kind: 'number', digits: symbol, annotation };
			}
			const match = /[+-]?\d+$/.exec(symbol);
			let atomText = symbol;
			let exponent: number | null = null;
			if (match) {
				atomText = symbol.slice(0, match.index);
				if (atomText.length === 0) {
					throw new UcumEvalError(
						'parse',
						`${rustQuote(symbol)} at position ${position}: a number in a unit expression has no sign`
					);
				}
				const parsed = Number(match[0]);
				if (!Number.isSafeInteger(parsed) || parsed < I32_MIN || parsed > I32_MAX) {
					throw new UcumEvalError(
						'parse',
						`${rustQuote(symbol)} at position ${position}: the exponent is out of range`
					);
				}
				exponent = parsed;
			}
			const [prefix, atom] = resolveSymbol(atomText, position, mode);
			return { kind: 'unit', prefix, atom, exponent, annotation };
		};

		const parseComponent = (depth: number): ComponentNode => {
			const start = pos;
			const b = peek();
			if (b === undefined || b === 41) {
				throw new UcumEvalError(
					'parse',
					`expected a unit, number, annotation, or parenthesized term at position ${start}`
				);
			}
			if (b === 46 || b === 47) {
				throw new UcumEvalError(
					'parse',
					`unexpected operator ${rustQuote(charAt(start), "'")} at position ${start}: an operator must sit between two terms (only a leading '/' may start the whole expression)`
				);
			}
			if (b === 40) {
				if (depth >= MAX_DEPTH) {
					throw new UcumEvalError('parse', `parentheses nested too deeply at position ${start}`);
				}
				pos += 1;
				const inner = parseTerm(depth + 1);
				if (peek() !== 41) {
					throw new UcumEvalError('parse', `'(' at position ${start} is never closed`);
				}
				pos += 1;
				return { kind: 'group', term: inner, annotation: optionalAnnotation() };
			}
			if (b === 123) {
				return { kind: 'annotation', text: parseAnnotation() };
			}
			const sym = readSymbol();
			const annotation = optionalAnnotation();
			return classify(sym, start, annotation);
		};

		const parseTerm = (depth: number): TermNode => {
			const first = parseComponent(depth);
			const rest: Array<['.' | '/', ComponentNode]> = [];
			while (true) {
				const b = peek();
				if (b === 46) {
					pos += 1;
					rest.push(['.', parseComponent(depth)]);
				} else if (b === 47) {
					pos += 1;
					rest.push(['/', parseComponent(depth)]);
				} else if (b === undefined || b === 41) {
					break;
				} else {
					throw unexpected();
				}
			}
			return { first, rest };
		};

		let leadingSlash = false;
		if (peek() === 47) {
			leadingSlash = true;
			pos += 1;
		}
		const term = parseTerm(0);
		if (peek() !== undefined) {
			throw new UcumEvalError('parse', `')' at position ${pos} closes nothing`);
		}
		return { leadingSlash, term };
	}

	const formatComponent = (c: ComponentNode): string => {
		const ann = (text: string | null) => (text === null ? '' : `{${text}}`);
		switch (c.kind) {
			case 'unit':
				return `${c.prefix ?? ''}${c.atom}${c.exponent === null ? '' : String(c.exponent)}${ann(c.annotation)}`;
			case 'number':
				return `${c.digits}${ann(c.annotation)}`;
			case 'annotation':
				return `{${c.text}}`;
			case 'group':
				return `(${formatTerm(c.term)})${ann(c.annotation)}`;
		}
	};

	const formatTerm = (t: TermNode): string =>
		[formatComponent(t.first), ...t.rest.map(([op, c]) => `${op}${formatComponent(c)}`)].join('');

	const formatExpression = (e: ExpressionNode): string =>
		`${e.leadingSlash ? '/' : ''}${formatTerm(e.term)}`;

	const displayComponent = (c: ComponentNode): string => {
		const ann = (text: string | null) => (text === null ? '' : ` {${text}}`);
		switch (c.kind) {
			case 'unit': {
				const prefixName = c.prefix ? (prefixByCs.get(c.prefix)?.name ?? '') : '';
				const atomName = atomByCs.get(c.atom)?.names[0] ?? c.atom;
				const exp = c.exponent !== null && c.exponent !== 1 ? ` ^ ${c.exponent}` : '';
				return `(${prefixName}${atomName}${exp})${ann(c.annotation)}`;
			}
			case 'number':
				return `${c.digits}${ann(c.annotation)}`;
			case 'annotation':
				return `{${c.text}}`;
			case 'group':
				return `(${displayTerm(c.term)})${ann(c.annotation)}`;
		}
	};

	const displayTerm = (t: TermNode): string => {
		let out = displayComponent(t.first);
		for (const [op, next] of t.rest) {
			out += op === '.' ? ' * ' : ' / ';
			out += displayComponent(next);
		}
		return out;
	};

	const formatDisplayName = (e: ExpressionNode): string =>
		`${e.leadingSlash ? '1 / ' : ''}${displayTerm(e.term)}`;

	// Lazy atom definition evaluation cache.
	const atomValues = new Map<string, EvalValue>();
	const visiting = new Set<string>();

	function getAtomValue(code: string): EvalValue {
		const cached = atomValues.get(code);
		if (cached) return cached;
		const atom = atomByCs.get(code);
		if (!atom) {
			throw new UcumEvalError('parse', `unresolved atom ${JSON.stringify(code)}`);
		}
		if (atom.kind === 'base' || atom.definition === null) {
			const val: EvalValue = { magnitude: MAG_ONE, dims: new Map([[atom.code, 1]]), special: null };
			atomValues.set(code, val);
			return val;
		}
		if (visiting.has(code)) {
			throw new UcumEvalError('parse', `circular definition for ${JSON.stringify(code)}`);
		}
		visiting.add(code);
		try {
			if (atom.kind === 'special') {
				const match = /^([A-Za-z0-9]+)\(([^ ]+) (.+)\)$/.exec(atom.definition);
				if (!match) {
					throw new UcumEvalError('special', `invalid special definition for ${atom.code}`);
				}
				const [, fnName, fnValText, fnUnitText] = match;
				const tree = parseExpression(fnUnitText, 'sensitive');
				const inner = evaluateTree(tree);
				const val: EvalValue = {
					magnitude: mulMagnitude(magnitudeFromDecimal(fnValText), inner.magnitude),
					dims: inner.dims,
					special: { name: fnName, properMagnitude: MAG_ONE }
				};
				atomValues.set(code, val);
				return val;
			}
			const space = atom.definition.indexOf(' ');
			const valText = space === -1 ? '1' : atom.definition.slice(0, space);
			const unitText = space === -1 ? atom.definition : atom.definition.slice(space + 1);
			const tree = parseExpression(unitText, 'sensitive');
			const inner = evaluateTree(tree);
			if (atom.kind === 'arbitrary') {
				let dependsOnArbitrary = false;
				for (const dimCode of inner.dims.keys()) {
					if (atomByCs.get(dimCode)?.kind === 'arbitrary') {
						dependsOnArbitrary = true;
						break;
					}
				}
				if (!dependsOnArbitrary) {
					const val: EvalValue = {
						magnitude: MAG_ONE,
						dims: new Map([[atom.code, 1]]),
						special: null
					};
					atomValues.set(code, val);
					return val;
				}
			}
			const val: EvalValue = {
				magnitude: mulMagnitude(magnitudeFromDecimal(valText), inner.magnitude),
				dims: inner.dims,
				special: null
			};
			atomValues.set(code, val);
			return val;
		} finally {
			visiting.delete(code);
		}
	}

	function evaluateComponent(c: ComponentNode): EvalValue {
		switch (c.kind) {
			case 'unit': {
				const atomVal = getAtomValue(c.atom);
				const prefixMag = c.prefix
					? magnitudeFromDecimal(prefixByCs.get(c.prefix)?.value ?? '1')
					: MAG_ONE;
				const exp = c.exponent ?? 1;
				if (atomVal.special) {
					if (exp !== 1) {
						throw new UcumEvalError('special', 'a special unit cannot be raised to a power');
					}
					return {
						magnitude: prefixMag,
						dims: new Map(atomVal.dims),
						special: { name: atomVal.special.name, properMagnitude: atomVal.magnitude }
					};
				}
				return {
					magnitude: powiMagnitude(mulMagnitude(prefixMag, atomVal.magnitude), exp),
					dims: powerDims(atomVal.dims, exp),
					special: null
				};
			}
			case 'number':
				return { magnitude: magnitudeFromDecimal(c.digits), dims: new Map(), special: null };
			case 'annotation':
				return { magnitude: MAG_ONE, dims: new Map(), special: null };
			case 'group':
				return evaluateTerm(c.term);
		}
	}

	function evaluateTerm(t: TermNode): EvalValue {
		let acc = evaluateComponent(t.first);
		for (const [op, next] of t.rest) {
			acc = combineValues(acc, evaluateComponent(next), op);
		}
		return acc;
	}

	function evaluateTree(tree: ExpressionNode): EvalValue {
		let acc = evaluateComponent(tree.term.first);
		if (tree.leadingSlash) {
			acc = combineValues({ magnitude: MAG_ONE, dims: new Map(), special: null }, acc, '/');
		}
		for (const [op, next] of tree.term.rest) {
			acc = combineValues(acc, evaluateComponent(next), op);
		}
		return acc;
	}

	// Evaluates an expression, naming it in a failure as the crate does.
	function evaluate(text: string, tree: ExpressionNode): EvalValue {
		try {
			return evaluateTree(tree);
		} catch (err) {
			if (!(err instanceof UcumEvalError) || (err.kind !== 'special' && err.kind !== 'overflow')) throw err;
			throw new UcumEvalError(err.kind, `${rustQuote(text)}: ${err.message}`);
		}
	}

	const notFinite = (text: string): string => `${rustQuote(text)}: the result is not a finite number`;

	const notCommensurable = (from: string, to: string, source: Dims, target: Dims): string =>
		`cannot convert ${rustQuote(from)} to ${rustQuote(to)}: dimensions differ (${dimsToString(source)} vs ${dimsToString(target)})`;

	function inspectExpression(expression: string, caseInsensitive = false): InspectResult {
		const mode: CaseMode = caseInsensitive ? 'insensitive' : 'sensitive';
		try {
			const tree = parseExpression(expression, mode);
			const normalized = formatExpression(tree);
			const displayName = formatDisplayName(tree);
			const val = evaluate(expression, tree);
			if (val.special) {
				return {
					ok: true,
					normalized,
					displayName,
					canonical: null,
					canonicalUnit: dimsToString(val.dims),
					isDimensionless: val.dims.size === 0,
					error: `${rustQuote(expression)}: a special unit is not on a ratio scale, so it has no canonical multiple; convert values instead`
				};
			}
			const mag = magnitudeToF64(val.magnitude);
			if (!Number.isFinite(mag) || mag <= 0) {
				return {
					ok: true,
					normalized,
					displayName,
					canonical: null,
					canonicalUnit: dimsToString(val.dims),
					isDimensionless: val.dims.size === 0,
					error: notFinite(expression)
				};
			}
			const canonicalUnit = dimsToString(val.dims);
			return {
				ok: true,
				normalized,
				displayName,
				canonical: `${formatNumber(mag)} ${canonicalUnit}`,
				canonicalUnit,
				isDimensionless: val.dims.size === 0
			};
		} catch (err) {
			return { ok: false, error: err instanceof Error ? err.message : String(err) };
		}
	}

	function validateExpression(expression: string, caseInsensitive = false): { ok: boolean; error?: string } {
		const mode: CaseMode = caseInsensitive ? 'insensitive' : 'sensitive';
		try {
			parseExpression(expression, mode);
			return { ok: true };
		} catch (err) {
			return { ok: false, error: err instanceof Error ? err.message : String(err) };
		}
	}

	function displayName(expression: string, caseInsensitive = false): string {
		if (expression === '') return '(unity)';
		const tree = parseExpression(expression, caseInsensitive ? 'insensitive' : 'sensitive');
		return formatDisplayName(tree);
	}

	function convertValue(
		valueInput: number | string,
		from: string,
		to: string,
		caseInsensitive = false
	): ConvertResult {
		const mode: CaseMode = caseInsensitive ? 'insensitive' : 'sensitive';
		const value =
			typeof valueInput === 'number'
				? valueInput
				: /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(valueInput.trim())
					? Number(valueInput.trim())
					: NaN;
		if (!Number.isFinite(value)) {
			return { ok: false, error: `invalid number ${rustQuote(String(valueInput))}` };
		}
		const conversion = () => `${rustNumber(value)} ${from} -> ${to}`;
		try {
			const fromTree = parseExpression(from, mode);
			const source = evaluate(from, fromTree);
			const fromDisplay = formatDisplayName(fromTree);

			let toTree: ExpressionNode;
			let target: EvalValue;
			try {
				toTree = parseExpression(to, mode);
				target = evaluate(to, toTree);
			} catch (err) {
				if (err instanceof UcumEvalError && err.kind === 'zero-factor') {
					const candidateTree = parseExpression(to, mode, true);
					const candidate = evaluate(to, candidateTree);
					if (!dimsEqual(source.dims, candidate.dims)) {
						throw new UcumEvalError(
							'not-commensurable',
							notCommensurable(from, to, source.dims, candidate.dims)
						);
					}
					if (isZeroFloat(candidate.magnitude.mantissa)) {
						throw new UcumEvalError('non-finite', notFinite(conversion()));
					}
				}
				throw err;
			}

			const toDisplay = formatDisplayName(toTree);
			if (!dimsEqual(source.dims, target.dims)) {
				return {
					ok: false,
					fromDisplay,
					toDisplay,
					error: notCommensurable(from, to, source.dims, target.dims)
				};
			}

			let result: number;
			try {
				result = convertScales(value, source, target);
			} catch (err) {
				if (!(err instanceof UcumEvalError) || err.kind !== 'overflow') throw err;
				// The crate names the pair here, without the value.
				throw new UcumEvalError('overflow', `${rustQuote(`${from} -> ${to}`)}: ${err.message}`);
			}

			if (!Number.isFinite(result)) {
				return {
					ok: false,
					fromDisplay,
					toDisplay,
					error: notFinite(conversion())
				};
			}
			return {
				ok: true,
				value: result,
				formatted: formatNumber(result),
				fromDisplay,
				toDisplay
			};
		} catch (err) {
			return { ok: false, error: err instanceof Error ? err.message : String(err) };
		}
	}

	return {
		validate: validateExpression,
		displayName,
		inspect: inspectExpression,
		convert: convertValue
	};
}
