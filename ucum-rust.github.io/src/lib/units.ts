// Typed access to the data scripts/gen-units.js generates from the crate.

import table from './generated/units.json';
import generatedExamples from './generated/examples.json';

export type Kind = 'base' | 'derived' | 'special' | 'arbitrary';

export type Unit = {
	code: string;
	codeCi: string;
	names: string[];
	printSymbol: string | null;
	property: string;
	class: string | null;
	kind: Kind;
	isMetric: boolean;
	definition: string | null;
	canonicalMagnitude: string | null;
	canonicalUnit: string | null;
};

export type Prefix = {
	code: string;
	codeCi: string;
	name: string;
	printSymbol: string;
	value: string;
};

export type Table = {
	crateVersion: string;
	ucumVersion: string;
	revisionDate: string;
	notice: string;
	prefixes: Prefix[];
	units: Unit[];
};

export type Examples = {
	expressions: { expression: string; display: string; canonical: string | null; note: string | null }[];
	conversions: { value: string; from: string; to: string; ok: boolean; result: string }[];
	invalid: { expression: string; error: string }[];
};

export const ucumTable = table as Table;
export const examples = generatedExamples as Examples;

export const kinds: Kind[] = ['base', 'derived', 'special', 'arbitrary'];

export const countByKind = (kind: Kind): number =>
	ucumTable.units.filter((unit) => unit.kind === kind).length;
