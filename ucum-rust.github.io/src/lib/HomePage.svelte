<script lang="ts">
	// The home page, for any locale. `rooted` is true on `/` (the default
	// locale without a prefix) and false on `/<locale>/`.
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
	import { createEvaluator } from '#lib/ucum-eval.js';
	import { ui, fmt } from '#lib/i18n.js';
	import { hero } from '#lib/content.js';
	import { LOCALE_LABELS, WORLD_LOCALES, bcp47, prefix, type Locale } from '#lib/locales.js';
	import { scrollable } from '#lib/scrollable.js';
	import { homeJsonLd, jsonLdScript } from '#lib/schema.js';

	let { locale, rooted }: { locale: Locale; rooted: boolean } = $props();

	const t = $derived(ui(locale));
	const h = $derived(hero(locale));
	const base = $derived(prefix(locale, rooted));
	const versions = { version: ucumTable.ucumVersion, date: ucumTable.revisionDate };
	const evaluator = createEvaluator(ucumTable);

	let convValue = $state('37');
	let convFrom = $state('Cel');
	let convTo = $state('[degF]');
	let convCi = $state(false);

	const convResult = $derived(evaluator.convert(convValue, convFrom, convTo, convCi));
	const fromInspect = $derived(evaluator.inspect(convFrom, convCi));
	const toInspect = $derived(evaluator.inspect(convTo, convCi));

	const install = $derived(`cargo add ucum          # ${t.installLibrary}
cargo install ucum-cli       # ${t.installCli}
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)

# Shell installer (macOS, Linux; cargo-dist)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.sh | sh

# PowerShell installer (Windows; cargo-dist)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.ps1 | iex"

# Debian, Ubuntu (amd64, arm64)
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://ucum-rust.github.io/apt/ucum-cli.asc | sudo tee /etc/apt/keyrings/ucum-cli.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/ucum-cli.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/ucum-cli.sources >/dev/null
Types: deb
URIs: https://ucum-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/ucum-cli.asc
SOURCES

sudo apt update && sudo apt install ucum`);

	const quickStart = `use ucum::{ucum, Quantity};

let ucum = ucum()?;

assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err()); // mg/(12.h)

assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
let f = ucum.convert(37.0, "Cel", "[degF]")?; // 98.6

assert_eq!(ucum.canonical("J")?.unit(), "g.m2.s-2");
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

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

	const stats = $derived([
		{ value: ucumTable.units.length, label: t.statUnits },
		{ value: ucumTable.prefixes.length, label: t.statPrefixes },
		{ value: countByKind('special'), label: t.statSpecial },
		{ value: countByKind('arbitrary'), label: t.statArbitrary },
		{ value: 0, label: t.statDependencies }
	]);

	const cards = $derived([
		{ heading: t.cardTableHeading, html: fmt(t.cardTableHtml, versions) },
		{ heading: t.cardConformanceHeading, html: t.cardConformanceHtml },
		{ heading: t.cardSpecialHeading, html: t.cardSpecialHtml },
		{ heading: t.cardArbitraryHeading, html: t.cardArbitraryHtml },
		{ heading: t.cardExactHeading, html: t.cardExactHtml },
		{ heading: t.cardSafeHeading, html: t.cardSafeHtml }
	]);
</script>

<svelte:head>
	<meta name="description" content={t.metaHome} />
	{@html jsonLdScript(homeJsonLd({ locale, rooted, description: t.metaHome }))}
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="ucum-rust">
				{#snippet media()}
					<TagGroup label={t.projectTags}>
						<Tag label={t.tagLanguage}>Rust</Tag>
						<Tag label={t.tagStandard}>UCUM {ucumTable.ucumVersion}</Tag>
						<Tag label={t.tagDependencies}>{t.tagZeroDependencies}</Tag>
						<Tag label={t.tagLicense}>MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</Tag>
					</TagGroup>
				{/snippet}
				<h1>{h.headline}</h1>
				<p class="subheadline">{h.subheadline}</p>
				<p>{@html h.introHtml}</p>
				<p class="translations">
					{t.translations}
					{#each WORLD_LOCALES as code, i (code)}<a
							href="/{code}/"
							lang={bcp47(code)}
							hreflang={bcp47(code)}
							aria-current={code === locale ? 'page' : undefined}>{LOCALE_LABELS[code]}</a
						>{i < WORLD_LOCALES.length - 1 ? ', ' : ''}{/each}
				</p>
				<div class="cta-row">
					<ActionLink href="https://github.com/ucum-rust/ucum-rust">{t.ctaGitHub}</ActionLink>
					<ActionLink class="secondary" href="{base}/units/">{t.ctaUnits}</ActionLink>
					<ActionLink class="secondary" href="https://docs.rs/ucum">{t.ctaDocs}</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="features-heading">
		<div class="container">
			<h2 id="features-heading">{t.featuresHeading}</h2>
			<div class="stat-row">
				{#each stats as stat (stat.label)}
					<div class="stat">
						<strong>{stat.value}</strong>
						<span>{stat.label}</span>
					</div>
				{/each}
			</div>
			<div class="card-grid">
				{#each cards as card (card.heading)}
					<Card heading={card.heading} headingLevel={3}>
						<p>{@html card.html}</p>
					</Card>
				{/each}
			</div>
		</div>
	</section>

	<section aria-labelledby="quick-start-heading">
		<div class="container">
			<h2 id="quick-start-heading">{t.quickStartHeading}</h2>
			<pre class="code-block" dir="ltr" role="region" aria-label={t.installLabel} {@attach scrollable()}><code>{install}</code></pre>
			<!-- Not Lily's CodeBlock: 0.13 renders its own <pre> with an indent inside it. -->
			<pre class="code-block" dir="ltr" role="region" aria-label={t.quickStartLabel} {@attach scrollable()}><code
					>{quickStart}</code
				></pre>
		</div>
	</section>

	<section aria-labelledby="examples-heading">
		<div class="container">
			<h2 id="examples-heading">{t.examplesHeading}</h2>
			<p class="muted">{@html t.examplesIntroHtml}</p>
			<div class="table-scroll" {@attach scrollable(t.examplesLabel)}>
				<DataTable label={t.examplesLabel}>
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">{t.colExpression}</DataTableTH>
							<DataTableTH scope="col">{t.colDisplayName}</DataTableTH>
							<DataTableTH scope="col">{t.colCanonical}</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each examples.expressions as example (example.expression)}
							<DataTableRow>
								<DataTableTD><code>{example.expression}</code></DataTableTD>
								<DataTableTD><span lang="en">{example.display}</span></DataTableTD>
								<DataTableTD>
									{#if example.canonical}
										<code>{example.canonical}</code>
									{:else}
										<span class="muted" lang="en">{example.note}</span>
									{/if}
								</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>

			<div class="converter-panel">
				<h3>{t.conversionsHeading}</h3>
				<form class="converter-form" onsubmit={(e) => e.preventDefault()}>
					<label class="converter-field">
						<span>{t.colValue}</span>
						<input class="search-input" type="text" inputmode="decimal" bind:value={convValue} dir="ltr" />
					</label>
					<label class="converter-field">
						<span>{t.colFrom}</span>
						<input class="search-input" type="text" bind:value={convFrom} dir="ltr" />
					</label>
					<label class="converter-field">
						<span>{t.colTo}</span>
						<input class="search-input" type="text" bind:value={convTo} dir="ltr" />
					</label>
					<label class="converter-toggle">
						<input type="checkbox" bind:checked={convCi} />
						<span>{t.colCaseInsensitive}</span>
					</label>
				</form>
				<div class="converter-output" aria-live="polite">
					{#if convResult.ok}
						<p class="converter-result">
							<strong>{t.colResult}:</strong>
							<bdi dir="ltr">
								{convValue.trim()} <code>{fromInspect.normalized ?? convFrom}</code> =
								<strong>{convResult.formatted}</strong> <code>{toInspect.normalized ?? convTo}</code>
							</bdi>
						</p>
						{#if fromInspect.ok || toInspect.ok}
							<dl class="converter-meta">
								{#if fromInspect.ok}
									<div>
										<dt>{t.colFrom} — {t.colDisplayName}</dt>
										<dd><bdi dir="ltr" lang="en">{fromInspect.displayName}</bdi></dd>
									</div>
									<div>
										<dt>{t.colFrom} — {t.colCanonical}</dt>
										<dd>
											{#if fromInspect.canonical}
												<code>{fromInspect.canonical}</code>
											{:else}
												<span class="muted" lang="en">{fromInspect.error}</span>
											{/if}
										</dd>
									</div>
								{/if}
								{#if toInspect.ok}
									<div>
										<dt>{t.colTo} — {t.colDisplayName}</dt>
										<dd><bdi dir="ltr" lang="en">{toInspect.displayName}</bdi></dd>
									</div>
									<div>
										<dt>{t.colTo} — {t.colCanonical}</dt>
										<dd>
											{#if toInspect.canonical}
												<code>{toInspect.canonical}</code>
											{:else}
												<span class="muted" lang="en">{toInspect.error}</span>
											{/if}
										</dd>
									</div>
								{/if}
							</dl>
						{/if}
					{:else}
						<Alert type="error" heading={t.colError}>
							<p lang="en">{convResult.error}</p>
						</Alert>
					{/if}
				</div>
			</div>

			<div class="two-column">
				<div>
					<h3>{t.conversionsHeading}</h3>
					<div class="table-scroll" {@attach scrollable(t.conversionsLabel)}>
						<DataTable label={t.conversionsLabel}>
							<DataTableHead>
								<DataTableRow>
									<DataTableTH scope="col">{t.colFrom}</DataTableTH>
									<DataTableTH scope="col">{t.colTo}</DataTableTH>
									<DataTableTH scope="col">{t.colResult}</DataTableTH>
								</DataTableRow>
							</DataTableHead>
							<DataTableBody>
								{#each examples.conversions as c (c.from + c.to)}
									<DataTableRow>
										<DataTableTD class="number"
											><button
												type="button"
												class="example-load"
												onclick={() => {
													convValue = c.value;
													convFrom = c.from;
													convTo = c.to;
													convCi = false;
												}}><bdi dir="ltr">{c.value} <code>{c.from}</code></bdi></button
											></DataTableTD
										>
										<DataTableTD><code>{c.to}</code></DataTableTD>
										{#if c.ok}
											<DataTableTD class="number"><bdi dir="ltr">{c.result}</bdi></DataTableTD>
										{:else}
											<DataTableTD><span class="muted" lang="en">{c.result}</span></DataTableTD>
										{/if}
									</DataTableRow>
								{/each}
							</DataTableBody>
						</DataTable>
					</div>
				</div>
				<div>
					<h3>{t.errorsHeading}</h3>
					<div class="table-scroll" {@attach scrollable(t.errorsLabel)}>
						<DataTable label={t.errorsLabel}>
							<DataTableHead>
								<DataTableRow>
									<DataTableTH scope="col">{t.colExpression}</DataTableTH>
									<DataTableTH scope="col">{t.colError}</DataTableTH>
								</DataTableRow>
							</DataTableHead>
							<DataTableBody>
								{#each examples.invalid as bad (bad.expression)}
									<DataTableRow>
										<DataTableTD><code>{bad.expression}</code></DataTableTD>
										<DataTableTD><span lang="en">{bad.error}</span></DataTableTD>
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
			<h2 id="cli-heading">{t.cliHeading}</h2>
			<p>{@html t.cliIntroHtml}</p>
			<pre class="code-block" dir="ltr" role="region" aria-label={t.cliLabel} {@attach scrollable()}><code>{cli}</code></pre>
		</div>
	</section>

	<section aria-labelledby="compare-heading">
		<div class="container">
			<h2 id="compare-heading">{t.compareHeading}</h2>
			<div class="table-scroll" {@attach scrollable(t.compareLabel)}>
				<DataTable label={t.compareLabel}>
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">{t.colCrate}</DataTableTH>
							<DataTableTH scope="col">{t.colStatus}</DataTableTH>
							<DataTableTH scope="col">{t.colNotes}</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						<DataTableRow>
							<DataTableTD
								><a href="https://crates.io/crates/ucum-units"><code>ucum-units</code></a></DataTableTD
							>
							<DataTableTD>{t.status2}</DataTableTD>
							<DataTableTD>{@html t.notes2Html}</DataTableTD>
						</DataTableRow>
						<DataTableRow>
							<DataTableTD
								><a href="https://crates.io/crates/octofhir-ucum"><code>octofhir-ucum</code></a
								></DataTableTD
							>
							<DataTableTD>{t.status3}</DataTableTD>
							<DataTableTD>{@html t.notes3Html}</DataTableTD>
						</DataTableRow>
						<DataTableRow>
							<DataTableTD><strong><code>ucum</code></strong></DataTableTD>
							<DataTableTD>{ucumTable.crateVersion}</DataTableTD>
							<DataTableTD>{t.notes4}</DataTableTD>
						</DataTableRow>
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="license-heading">
		<div class="container">
			<h2 id="license-heading">{t.licenseHeading}</h2>
			<Alert type="info" heading={t.licenseAlertHeading}>
				<p>{@html t.licenseBodyHtml}</p>
			</Alert>
		</div>
	</section>
</main>
