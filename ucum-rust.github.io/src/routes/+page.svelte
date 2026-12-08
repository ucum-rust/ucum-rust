<script lang="ts">
	import {
		Hero,
		HeroHeadline,
		ActionLink,
		Card,
		Tag,
		TagGroup,
		Alert,
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { ucumTable, examples, countByKind } from '#lib/units.js';

	const install = `cargo add ucum-rust          # the library
cargo install ucum-rust      # the \`ucum\` command-line tool`;

	const quickStart = `use ucum_rust::{ucum, Quantity};

let ucum = ucum()?;

// Validate.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err()); // needs an operator: mg/(12.h)

// Convert, including special units.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
let f = ucum.convert(37.0, "Cel", "[degF]")?; // 98.6

// Canonical form and commensurability.
assert_eq!(ucum.canonical("J")?.unit(), "g.m2.s-2");
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Quantities and readable names.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));
assert_eq!(ucum.display_name("mm2")?, "(millimeter ^ 2)");`;

	const cli = `$ ucum validate mg/dL 'mg/12h'
valid	mg/dL
invalid	mg/12h	invalid unit "mg/12h": unknown unit "12h" at position 3

$ ucum convert 98.6 '[degF]' Cel
37

$ ucum canonical N
1000 g.m.s-2

$ ucum info '[in_i]'
code:          [in_i]
name:          inch
property:      length
definition:    254e-2 cm
canonical:     0.0254 m`;

	const stats = [
		{ value: ucumTable.units.length, label: 'unit atoms' },
		{ value: ucumTable.prefixes.length, label: 'prefixes' },
		{ value: countByKind('special'), label: 'special units' },
		{ value: countByKind('arbitrary'), label: 'arbitrary units' },
		{ value: 0, label: 'dependencies' }
	];
</script>

<svelte:head>
	<meta
		name="description"
		content="ucum-rust: the Unified Code for Units of Measure (UCUM) for Rust. Parse, validate, canonicalize, and convert unit expressions, including special and arbitrary units. Zero dependencies."
	/>
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="ucum-rust">
				{#snippet media()}
					<TagGroup label="Project tags">
						<Tag label="Language">Rust</Tag>
						<Tag label="Standard">UCUM {ucumTable.ucumVersion}</Tag>
						<Tag label="Dependencies">Zero dependencies</Tag>
						<Tag label="License">MIT OR Apache-2.0</Tag>
					</TagGroup>
				{/snippet}
				<h1>UCUM units of measure for Rust</h1>
				<p>
					Parse, validate, canonicalize, and convert
					<a href="https://ucum.org/">Unified Code for Units of Measure</a> expressions, such as
					<code>mg/dL</code>, <code>10*3/uL</code>, <code>mm[Hg]</code>, and <code>Cel</code>, the
					units that HL7 FHIR, LOINC, and laboratory systems exchange. The whole UCUM table, special and
					arbitrary units included, conformance-tested, with no dependencies.
				</p>
				<div class="cta-row">
					<ActionLink href="https://github.com/ucum-rust/ucum-rust">View on GitHub</ActionLink>
					<ActionLink class="secondary" href="/units">Browse the units</ActionLink>
					<ActionLink class="secondary" href="https://docs.rs/ucum-rust">API docs</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="features-heading">
		<div class="container">
			<h2 id="features-heading">What you get</h2>
			<div class="stat-row">
				{#each stats as stat (stat.label)}
					<div class="stat">
						<strong>{stat.value}</strong>
						<span>{stat.label}</span>
					</div>
				{/each}
			</div>
			<div class="card-grid">
				<Card heading="The complete, official table" headingLevel={3}>
					<p>
						The crate embeds the official <code>ucum-essence.xml</code> (UCUM {ucumTable.ucumVersion},
						revision {ucumTable.revisionDate}) byte for byte, and can load any other revision at run time.
					</p>
				</Card>
				<Card heading="Conformance-tested" headingLevel={3}>
					<p>
						It passes every case of the UCUM functional test suite: 558 validation cases, plus display
						names, conversions, multiplication, and division.
					</p>
				</Card>
				<Card heading="Special units" headingLevel={3}>
					<p>
						Units on non-ratio scales convert through their functions: <code>Cel</code>,
						<code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> and the other
						bels, and more. Misuse, such as <code>Cel/s</code>, is a typed error.
					</p>
				</Card>
				<Card heading="Arbitrary units" headingLevel={3}>
					<p>
						Procedure-defined units such as <code>[iU]</code> and <code>[CFU]</code> are separate
						dimensions, so <code>[iU]/L</code> converts to <code>[iU]/mL</code> but never to
						<code>[CFU]</code>.
					</p>
				</Card>
				<Card heading="Exact decimals" headingLevel={3}>
					<p>
						Decimal factors are combined exactly, so <code>1 [in_i]</code> is exactly
						<code>2.54 cm</code> and <code>1 [ft_i]</code> is exactly <code>12 [in_i]</code>, with no
						floating-point drift.
					</p>
				</Card>
				<Card heading="Safe by construction" headingLevel={3}>
					<p>
						There are no dependencies and no <code>unsafe</code> code, and no input can make it panic.
						Errors are typed and give the position of the problem.
					</p>
				</Card>
			</div>
		</div>
	</section>

	<section aria-labelledby="quick-start-heading">
		<div class="container">
			<h2 id="quick-start-heading">Quick start</h2>
			<pre class="code-block" role="region" aria-label="Install commands"><code>{install}</code></pre>
			<p></p>
			<!-- Not Lily's CodeBlock: 0.13 renders its own <pre> with an indent inside it. -->
			<pre class="code-block" role="region" aria-label="Rust quick start example"><code
					>{quickStart}</code
				></pre>
		</div>
	</section>

	<section aria-labelledby="examples-heading">
		<div class="container">
			<h2 id="examples-heading">What UCUM makes of an expression</h2>
			<p class="muted">
				These columns are the output of the crate's <code>ucum</code> binary, generated when the site
				is built. Canonical forms use UCUM's base units, so mass is in grams and the mole is a pure
				number (6.02214076 × 10<sup>23</sup>).
			</p>
			<div class="table-scroll">
				<DataTable label="Example UCUM expressions">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Expression</DataTableTH>
							<DataTableTH scope="col">Display name</DataTableTH>
							<DataTableTH scope="col">Canonical form</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each examples.expressions as example (example.expression)}
							<DataTableRow>
								<DataTableTD><code>{example.expression}</code></DataTableTD>
								<DataTableTD>{example.display}</DataTableTD>
								<DataTableTD>
									{#if example.canonical}
										<code>{example.canonical}</code>
									{:else}
										<span class="muted">{example.note}</span>
									{/if}
								</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>

			<div class="two-column">
				<div>
					<h3>Conversions</h3>
					<div class="table-scroll">
						<DataTable label="Example conversions">
							<DataTableHead>
								<DataTableRow>
									<DataTableTH scope="col">From</DataTableTH>
									<DataTableTH scope="col">To</DataTableTH>
									<DataTableTH scope="col">Result</DataTableTH>
								</DataTableRow>
							</DataTableHead>
							<DataTableBody>
								{#each examples.conversions as c (c.from + c.to)}
									<DataTableRow>
										<DataTableTD class="number">{c.value} <code>{c.from}</code></DataTableTD>
										<DataTableTD><code>{c.to}</code></DataTableTD>
										{#if c.ok}
											<DataTableTD class="number">{c.result}</DataTableTD>
										{:else}
											<DataTableTD><span class="muted">{c.result}</span></DataTableTD>
										{/if}
									</DataTableRow>
								{/each}
							</DataTableBody>
						</DataTable>
					</div>
				</div>
				<div>
					<h3>Errors</h3>
					<div class="table-scroll">
						<DataTable label="Example invalid expressions">
							<DataTableHead>
								<DataTableRow>
									<DataTableTH scope="col">Expression</DataTableTH>
									<DataTableTH scope="col">Error</DataTableTH>
								</DataTableRow>
							</DataTableHead>
							<DataTableBody>
								{#each examples.invalid as bad (bad.expression)}
									<DataTableRow>
										<DataTableTD><code>{bad.expression}</code></DataTableTD>
										<DataTableTD>{bad.error}</DataTableTD>
									</DataTableRow>
								{/each}
							</DataTableBody>
						</DataTable>
					</div>
				</div>
			</div>
		</div>
	</section>

	<section aria-labelledby="cli-heading">
		<div class="container">
			<h2 id="cli-heading">Command line</h2>
			<p>
				<code>cargo install ucum-rust</code> installs <code>ucum</code>, with the subcommands
				<code>validate</code>, <code>convert</code>, <code>canonical</code>,
				<code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>,
				<code>table</code>, and <code>license</code>.
			</p>
			<pre class="code-block" role="region" aria-label="Command line examples"><code>{cli}</code
				></pre>
		</div>
	</section>

	<section aria-labelledby="compare-heading">
		<div class="container">
			<h2 id="compare-heading">Other UCUM crates</h2>
			<p>
				The <code>ucum</code> name on crates.io belongs to an earlier, partial implementation, so this
				crate is published as <code>ucum-rust</code> and imported as <code>ucum_rust</code>.
			</p>
			<div class="table-scroll">
				<DataTable label="UCUM crates compared">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Crate</DataTableTH>
							<DataTableTH scope="col">Status (Dec 2026)</DataTableTH>
							<DataTableTH scope="col">Notes</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						<DataTableRow>
							<DataTableTD><a href="https://crates.io/crates/ucum"><code>ucum</code></a></DataTableTD>
							<DataTableTD>0.1.0, last released 2020</DataTableTD>
							<DataTableTD>Partial: unit tables 6–23 and arbitrary units not implemented; CeCILL-B</DataTableTD>
						</DataTableRow>
						<DataTableRow>
							<DataTableTD
								><a href="https://crates.io/crates/ucum-units"><code>ucum-units</code></a></DataTableTD
							>
							<DataTableTD>0.1.0, 2026</DataTableTD>
							<DataTableTD>MIT; depends on <code>thiserror</code>; reads the XML with <code>roxmltree</code> at build time</DataTableTD>
						</DataTableRow>
						<DataTableRow>
							<DataTableTD
								><a href="https://crates.io/crates/octofhir-ucum"><code>octofhir-ucum</code></a
								></DataTableTD
							>
							<DataTableTD>0.9, 2026</DataTableTD>
							<DataTableTD>Apache-2.0; FHIRPath-oriented; <code>rust_decimal</code>, CLI, WASM; about a dozen dependencies</DataTableTD>
						</DataTableRow>
						<DataTableRow>
							<DataTableTD><strong><code>ucum-rust</code></strong></DataTableTD>
							<DataTableTD>{ucumTable.crateVersion}</DataTableTD>
							<DataTableTD>MIT OR Apache-2.0; zero dependencies; embeds the unmodified official table; passes the full functional test suite</DataTableTD>
						</DataTableRow>
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="license-heading">
		<div class="container">
			<h2 id="license-heading">Licensing</h2>
			<Alert type="info" heading="The UCUM table has its own license">
				<p>
					The crate's code is MIT OR Apache-2.0. The embedded UCUM table is the UCUM Work, copyright
					Regenstrief Institute, Inc., used unmodified under the
					<a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, which allows
					redistribution but not modified or derivative versions of the table. The crate never edits it,
					and neither does this site, whose unit browser displays the table as the crate reads it.
				</p>
			</Alert>
		</div>
	</section>
</main>
