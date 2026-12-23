// Schema.org JSON-LD entity, dataset, and FAQ markup so search engines and
// AI agents can verify official facts about ucum-rust and the UCUM table.

import { ucumTable } from './units.js';
import { bcp47, prefix, type Locale } from './locales.js';

export const SITE = 'https://ucum-rust.github.io';

export function jsonLdScript(data: unknown): string {
	const json = JSON.stringify(data).replace(/</g, '\\u003c');
	return `<script type="application/ld+json">${json}</` + 'script>';
}

export function homeJsonLd(opts: { locale: Locale; rooted: boolean; description: string }) {
	const base = prefix(opts.locale, opts.rooted);
	const pageUrl = `${SITE}${base}/`;
	const lang = bcp47(opts.locale);

	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'Organization',
				'@id': `${SITE}/#organization`,
				name: 'ucum-rust',
				url: `${SITE}/`,
				sameAs: [
					'https://github.com/ucum-rust',
					'https://github.com/ucum-rust/ucum-rust',
					'https://crates.io/crates/ucum',
					'https://docs.rs/ucum'
				]
			},
			{
				'@type': 'Person',
				'@id': `${SITE}/#author`,
				name: 'Joel Parker Henderson',
				email: 'joel@joelparkerhenderson.com'
			},
			{
				'@type': 'WebSite',
				'@id': `${SITE}/#website`,
				url: `${SITE}/`,
				name: 'ucum-rust',
				inLanguage: lang,
				publisher: { '@id': `${SITE}/#organization` }
			},
			{
				'@type': ['SoftwareSourceCode', 'SoftwareApplication'],
				'@id': `${SITE}/#software`,
				name: 'ucum-rust',
				alternateName: ['ucum', 'ucum-rust'],
				version: ucumTable.crateVersion,
				description: opts.description,
				inLanguage: lang,
				url: pageUrl,
				codeRepository: 'https://github.com/ucum-rust/ucum-rust',
				downloadUrl: 'https://crates.io/crates/ucum',
				installUrl: 'https://crates.io/crates/ucum',
				softwareHelp: 'https://docs.rs/ucum',
				programmingLanguage: {
					'@type': 'ComputerLanguage',
					name: 'Rust',
					version: '1.98'
				},
				runtimePlatform: 'Rust edition 2024 (MSRV 1.98)',
				applicationCategory: 'DeveloperApplication',
				operatingSystem: 'Linux, macOS, Windows',
				isAccessibleForFree: true,
				offers: {
					'@type': 'Offer',
					price: '0',
					priceCurrency: 'USD'
				},
				license: [
					'https://spdx.org/licenses/MIT.html',
					'https://spdx.org/licenses/Apache-2.0.html',
					'https://spdx.org/licenses/BSD-3-Clause.html',
					'https://spdx.org/licenses/GPL-2.0-only.html',
					'https://spdx.org/licenses/GPL-3.0-only.html'
				],
				author: { '@id': `${SITE}/#author` }
			},
			{
				'@type': 'FAQPage',
				'@id': `${pageUrl}#faq`,
				inLanguage: 'en',
				mainEntity: [
					{
						'@type': 'Question',
						name: 'What does ucum-rust implement?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: `Crate ucum v${ucumTable.crateVersion} (library ucum, CLI ucum) implements UCUM ${ucumTable.ucumVersion} using the official, unmodified ucum-essence.xml table (revision ${ucumTable.revisionDate}): all ${ucumTable.units.length} unit atoms and ${ucumTable.prefixes.length} prefixes. It passes all 558 UCUM functional validation test cases plus display-name, conversion, multiplication, and division suites, except conversion case 3-124, which expects an outdated value of [mu_0].`
						}
					},
					{
						'@type': 'Question',
						name: 'What are the dependencies, safety guarantees, and MSRV of ucum-rust?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'ucum-rust has zero runtime dependencies (criterion is the sole dev-dependency, used only for benchmarks), enforces #![forbid(unsafe_code)], denies panic-prone constructs via Clippy, returns typed ucum::Error diagnostics with byte positions, and targets Rust MSRV 1.98 (edition 2024).'
						}
					},
					{
						'@type': 'Question',
						name: 'How does ucum-rust handle special units, arbitrary units, and decimal precision?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'Special units on non-ratio scales (such as Cel, [degF], [pH], Np, and B[SPL]) convert through their official functions and reject algebraic composition (such as Cel/s) with Error::SpecialUnit. Arbitrary units (such as [iU] and [CFU]) each form their own distinct dimension. Decimal factors stay as mantissa × 10^exponent until final conversion, so 1 [in_i] is exactly 2.54 cm and 1 [ft_i] is exactly 12 [in_i].'
						}
					},
					{
						'@type': 'Question',
						name: 'How are ucum-rust and the embedded UCUM table licensed?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'The ucum crate and website source code are disjunctively licensed under MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. The embedded ucum-essence.xml table is the UCUM Work, copyright Regenstrief Institute, Inc., distributed unmodified under the UCUM License, Version 1.2 (https://unitsofmeasure.org/license). ucum-rust is an independent implementation not affiliated with, endorsed by, or certified by Regenstrief Institute, Inc. or The UCUM Organization.'
						}
					}
				]
			}
		]
	};
}

export function unitsJsonLd(opts: {
	locale: Locale;
	rooted: boolean;
	title: string;
	description: string;
}) {
	const base = prefix(opts.locale, opts.rooted);
	const unitsUrl = `${SITE}${base}/units/`;
	const lang = bcp47(opts.locale);

	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'WebPage',
				'@id': unitsUrl,
				url: unitsUrl,
				name: opts.title,
				description: opts.description,
				inLanguage: lang,
				isPartOf: { '@id': `${SITE}/#website` }
			},
			{
				'@type': 'Dataset',
				'@id': `${unitsUrl}#dataset`,
				name: `UCUM ${ucumTable.ucumVersion} Unit Atoms and Prefixes`,
				description: opts.description,
				version: `${ucumTable.ucumVersion} (${ucumTable.revisionDate})`,
				license: 'https://unitsofmeasure.org/license',
				isAccessibleForFree: true,
				creator: {
					'@type': 'Organization',
					name: 'Regenstrief Institute, Inc.',
					url: 'https://ucum.org/'
				},
				isBasedOn: 'https://github.com/ucum-org/ucum',
				keywords: ['UCUM', 'units of measure', 'HL7 FHIR', 'LOINC', 'Rust', 'ucum-rust']
			}
		]
	};
}
