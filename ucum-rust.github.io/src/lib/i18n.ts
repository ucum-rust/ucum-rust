// User-interface strings for every locale: the site frame (header, footer,
// pickers) and the page text that is not the hero. The hero headline,
// sub-headline, and introduction come from `locales/<code>/index.md` in the
// crate repo (see scripts/gen-units.js and #lib/content.ts).
//
// Values ending in `Html` hold trusted, authored markup (`<code>`, links)
// and are rendered with {@html}. `{name}` placeholders are filled by fmt().
//
// Unit names, properties, display names, and error messages come from the
// crate and the UCUM table. They stay in English: the UCUM License forbids
// modified versions of the table, and the crate's output is English.

import type { Locale } from './locales.js';

const EN = {
	siteTitle: 'ucum-rust — UCUM units of measure for Rust',
	unitsTitle: 'UCUM units — ucum-rust',
	metaHome:
		'ucum-rust: the Unified Code for Units of Measure (UCUM) for Rust. Parse, validate, canonicalize, and convert unit expressions, including special and arbitrary units. Zero dependencies.',
	metaUnits:
		'Browse all UCUM unit atoms and prefixes: codes, names, properties, definitions, and canonical forms, as computed by the ucum-rust crate.',
	skipToContent: 'Skip to content',
	brandTagline: 'UCUM for Rust',
	siteHeader: 'Site header',
	siteFooter: 'Site footer',
	navPrimary: 'Primary',
	navOverview: 'Overview',
	navUnits: 'Units',
	navApiDocs: 'API docs',
	pickerTheme: 'Color theme',
	pickerTextSize: 'Text size',
	pickerShare: 'Share this page',
	pickerLanguage: 'Language',
	shareCopyLink: 'Copy link',
	shareCopied: 'Link copied',
	shareCopyFailed: "Couldn't copy link",
	footerLicenseHtml:
		'Crate and site licensed <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Built with <a href="https://svelte.dev">SvelteKit</a> and the <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Unit data: the UCUM table, version {version} (revision {date}), reproduced unmodified. Its license notice, in the original English:',
	footerIndependent:
		'ucum-rust is an independent implementation. It is not affiliated with, endorsed by, or certified by Regenstrief Institute, Inc. or The UCUM Organization.',

	// Home page
	projectTags: 'Project tags',
	tagLanguage: 'Language',
	tagStandard: 'Standard',
	tagDependencies: 'Dependencies',
	tagZeroDependencies: 'Zero dependencies',
	tagLicense: 'License',
	ctaGitHub: 'View on GitHub',
	ctaUnits: 'Browse the units',
	ctaDocs: 'API docs',
	translations: 'Translations:',
	featuresHeading: 'What you get',
	statUnits: 'unit atoms',
	statPrefixes: 'prefixes',
	statSpecial: 'special units',
	statArbitrary: 'arbitrary units',
	statDependencies: 'dependencies',
	cardTableHeading: 'The complete, official table',
	cardTableHtml:
		'The crate embeds the official <code>ucum-essence.xml</code> (UCUM {version}, revision {date}) byte for byte, and can load any other revision at run time.',
	cardConformanceHeading: 'Conformance-tested',
	cardConformanceHtml:
		'It passes every case of the UCUM functional test suite: 558 validation cases, plus display names, conversions, multiplication, and division.',
	cardSpecialHeading: 'Special units',
	cardSpecialHtml:
		'Units on non-ratio scales convert through their functions: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> and the other bels, and more. Misuse, such as <code>Cel/s</code>, is a typed error.',
	cardArbitraryHeading: 'Arbitrary units',
	cardArbitraryHtml:
		'Procedure-defined units such as <code>[iU]</code> and <code>[CFU]</code> are separate dimensions, so <code>[iU]/L</code> converts to <code>[iU]/mL</code> but never to <code>[CFU]</code>.',
	cardExactHeading: 'Exact decimals',
	cardExactHtml:
		'Decimal factors are combined exactly, so <code>1 [in_i]</code> is exactly <code>2.54 cm</code> and <code>1 [ft_i]</code> is exactly <code>12 [in_i]</code>, with no floating-point drift.',
	cardSafeHeading: 'Safe by construction',
	cardSafeHtml:
		'There are no dependencies and no <code>unsafe</code> code, and no input can make it panic. Errors are typed and give the position of the problem.',
	quickStartHeading: 'Quick start',
	installLabel: 'Install commands',
	installLibrary: 'the library',
	installCli: 'the ucum command-line tool',
	quickStartLabel: 'Rust quick start example',
	examplesHeading: 'What UCUM makes of an expression',
	examplesIntroHtml:
		"These columns are the output of the crate's <code>ucum</code> binary, generated when the site is built, so display names and error messages are in English. Canonical forms use UCUM's base units, so mass is in grams and the mole is a pure number (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Example UCUM expressions',
	colExpression: 'Expression',
	colDisplayName: 'Display name',
	colCanonical: 'Canonical form',
	conversionsHeading: 'Conversions',
	conversionsLabel: 'Example conversions',
	colFrom: 'From',
	colTo: 'To',
	colResult: 'Result',
	errorsHeading: 'Errors',
	errorsLabel: 'Example invalid expressions',
	colError: 'Error',
	cliHeading: 'Command line',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installs <code>ucum</code>, with the subcommands <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code>, and <code>license</code>.',
	cliLabel: 'Command line examples',
	compareHeading: 'Other UCUM crates',
	compareIntroHtml:
		'The <code>ucum</code> name on crates.io belongs to an earlier, partial implementation, so this crate is published as <code>ucum-rust</code> and imported as <code>ucum_rust</code>.',
	compareLabel: 'UCUM crates compared',
	colCrate: 'Crate',
	colStatus: 'Status (Dec 2026)',
	colNotes: 'Notes',
	status1: '0.1.0, last released 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Partial: unit tables 6–23 and arbitrary units not implemented; CeCILL-B',
	notes2Html: 'MIT; depends on <code>thiserror</code>; reads the XML with <code>roxmltree</code> at build time',
	notes3Html:
		'Apache-2.0; FHIRPath-oriented; <code>rust_decimal</code>, CLI, WASM; about a dozen dependencies',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; zero dependencies; embeds the unmodified official table; passes the full functional test suite',
	licenseHeading: 'Licensing',
	licenseAlertHeading: 'The UCUM table has its own license',
	licenseBodyHtml:
		'The crate\'s code is MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. The embedded UCUM table is the UCUM Work, copyright Regenstrief Institute, Inc., used unmodified under the <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, which allows redistribution but not modified or derivative versions of the table. The crate never edits it, and neither does this site, whose unit browser displays the table as the crate reads it.',

	// Units page
	unitsHeading: 'UCUM units',
	unitsIntroHtml:
		'Every unit atom in UCUM {version} (revision {date}), as the <code>ucum-rust</code> crate reads them. Codes are case-sensitive; prefix a <em>metric</em> unit to scale it (<code>mg</code>, <code>kPa</code>, <code>uL</code>). The canonical column is computed by the crate: one of the unit, in UCUM\'s base units. Names and properties are shown as the UCUM table gives them, in English.',
	searchLabel: 'Search units by code, name, symbol, or property',
	searchPlaceholder: 'Search: inch, mm[Hg], pressure…',
	filterKind: 'Filter by kind',
	allKinds: 'All kinds',
	filterProperty: 'Filter by property',
	allProperties: 'All properties',
	showing: 'Showing {n} of {total}',
	kindBase: 'base',
	kindDerived: 'derived',
	kindSpecial: 'special',
	kindArbitrary: 'arbitrary',
	unitsTableLabel: 'UCUM unit atoms',
	colCode: 'Code',
	colName: 'Name',
	colProperty: 'Property',
	colKind: 'Kind',
	colMetric: 'Metric',
	colDefinition: 'Definition',
	colCanonicalShort: 'Canonical',
	yes: 'yes',
	no: 'no',
	noMatch: 'No unit matches. Try a name such as “liter” or a property such as “mass”.',
	prefixesHeading: 'Prefixes',
	prefixesIntroHtml:
		'Prefixes apply only to metric units. The exponent applies to both: <code>cm3</code> is 10<sup>−6</sup> m³.',
	prefixesLabel: 'UCUM prefixes',
	colCaseInsensitive: 'Case-insensitive',
	colSymbol: 'Symbol',
	colValue: 'Value',
	aboutHeading: 'About this data',
	aboutAlertHeading: 'Reproduced from the UCUM table',
	aboutBodyHtml:
		'Special units are on non-ratio scales and have no canonical multiple; arbitrary units are dimensions of their own. See the crate\'s <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> for how each is treated.'
};

export type Strings = typeof EN;

// British spelling, for en-gb and en-001. Proper nouns such as "UCUM License,
// Version 1.1" and "The UCUM Organization" keep their own spelling, and
// "liter" in noMatch stays a UCUM name a search can find.
const EN_GB: Partial<Strings> = {
	metaHome:
		'ucum-rust: the Unified Code for Units of Measure (UCUM) for Rust. Parse, validate, canonicalise, and convert unit expressions, including special and arbitrary units. Zero dependencies.',
	pickerTheme: 'Colour theme',
	footerData:
		'Unit data: the UCUM table, version {version} (revision {date}), reproduced unmodified. Its licence notice, in the original English:',
	tagLicense: 'Licence',
	licenseAlertHeading: 'The UCUM table has its own licence'
};

const ZH: Partial<Strings> = {
	siteTitle: 'ucum-rust — 面向 Rust 的 UCUM 计量单位',
	unitsTitle: 'UCUM 单位 — ucum-rust',
	metaHome:
		'ucum-rust：面向 Rust 的统一计量单位代码（UCUM）。解析、验证、规范化和换算单位表达式，包括特殊单位和任意单位。零依赖。',
	metaUnits: '浏览全部 UCUM 单位原子和前缀：代码、名称、属性、定义和规范形式，均由 ucum-rust crate 计算得出。',
	skipToContent: '跳到正文',
	brandTagline: '面向 Rust 的 UCUM',
	siteHeader: '网站页眉',
	siteFooter: '网站页脚',
	navPrimary: '主导航',
	navOverview: '概览',
	navUnits: '单位',
	navApiDocs: 'API 文档',
	pickerTheme: '颜色主题',
	pickerTextSize: '文字大小',
	pickerShare: '分享此页',
	pickerLanguage: '语言',
	shareCopyLink: '复制链接',
	shareCopied: '链接已复制',
	shareCopyFailed: '无法复制链接',
	footerLicenseHtml:
		'Crate 和网站均采用 <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> 许可 · 使用 <a href="https://svelte.dev">SvelteKit</a> 和 <a href="https://lilydesignsystem.github.io/">Lily Design System</a> 构建',
	footerData: '单位数据：UCUM 表 {version} 版（修订日期 {date}），未经修改地转载。其许可声明的英文原文如下：',
	footerIndependent:
		'ucum-rust 是独立实现，与 Regenstrief Institute, Inc. 或 The UCUM Organization 没有隶属关系，也未获得其认可或认证。',
	projectTags: '项目标签',
	tagLanguage: '语言',
	tagStandard: '标准',
	tagDependencies: '依赖',
	tagZeroDependencies: '零依赖',
	tagLicense: '许可证',
	ctaGitHub: '在 GitHub 上查看',
	ctaUnits: '浏览单位',
	ctaDocs: 'API 文档',
	translations: '译本：',
	featuresHeading: '功能一览',
	statUnits: '个单位原子',
	statPrefixes: '个前缀',
	statSpecial: '个特殊单位',
	statArbitrary: '个任意单位',
	statDependencies: '个依赖',
	cardTableHeading: '完整的官方表',
	cardTableHtml:
		'本 crate 逐字节嵌入官方 <code>ucum-essence.xml</code>（UCUM {version}，修订日期 {date}），也可以在运行时加载任何其他修订版。',
	cardConformanceHeading: '通过一致性测试',
	cardConformanceHtml: '它通过 UCUM 功能测试套件的每一个用例：558 个验证用例，以及显示名称、换算、乘法和除法用例。',
	cardSpecialHeading: '特殊单位',
	cardSpecialHtml:
		'非比例标度上的单位通过各自的函数换算：<code>Cel</code>、<code>[degF]</code>、<code>[pH]</code>、<code>Np</code>、<code>B[SPL]</code> 及其他贝尔单位等。误用（例如 <code>Cel/s</code>）会得到类型化的错误。',
	cardArbitraryHeading: '任意单位',
	cardArbitraryHtml:
		'由测定程序定义的单位（如 <code>[iU]</code> 和 <code>[CFU]</code>）各自构成独立的量纲，因此 <code>[iU]/L</code> 可以换算为 <code>[iU]/mL</code>，但永远不能换算为 <code>[CFU]</code>。',
	cardExactHeading: '精确的十进制',
	cardExactHtml:
		'十进制因子精确组合，因此 <code>1 [in_i]</code> 正好等于 <code>2.54 cm</code>，<code>1 [ft_i]</code> 正好等于 <code>12 [in_i]</code>，没有浮点误差。',
	cardSafeHeading: '安全的设计',
	cardSafeHtml: '没有依赖，没有 <code>unsafe</code> 代码，任何输入都不会导致 panic。错误是类型化的，并给出问题所在的位置。',
	quickStartHeading: '快速上手',
	installLabel: '安装命令',
	installLibrary: '库',
	installCli: 'ucum 命令行工具',
	quickStartLabel: 'Rust 快速上手示例',
	examplesHeading: 'UCUM 如何理解一个表达式',
	examplesIntroHtml:
		'这些列是 crate 的 <code>ucum</code> 程序在构建网站时生成的输出，因此显示名称和错误信息为英文。规范形式使用 UCUM 的基本单位，所以质量以克为单位，摩尔是一个纯数（6.02214076 × 10<sup>23</sup>）。',
	examplesLabel: 'UCUM 表达式示例',
	colExpression: '表达式',
	colDisplayName: '显示名称',
	colCanonical: '规范形式',
	conversionsHeading: '换算',
	conversionsLabel: '换算示例',
	colFrom: '从',
	colTo: '到',
	colResult: '结果',
	errorsHeading: '错误',
	errorsLabel: '无效表达式示例',
	colError: '错误',
	cliHeading: '命令行',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> 会安装 <code>ucum</code>，包含子命令 <code>validate</code>、<code>convert</code>、<code>canonical</code>、<code>commensurable</code>、<code>display</code>、<code>info</code>、<code>search</code>、<code>table</code> 和 <code>license</code>。',
	cliLabel: '命令行示例',
	compareHeading: '其他 UCUM crate',
	compareIntroHtml:
		'crates.io 上的 <code>ucum</code> 名称属于一个较早的、不完整的实现，因此本 crate 以 <code>ucum-rust</code> 发布，并以 <code>ucum_rust</code> 导入。',
	compareLabel: 'UCUM crate 比较',
	colCrate: 'Crate',
	colStatus: '状态（2026 年 12 月）',
	colNotes: '说明',
	status1: '0.1.0，最后发布于 2020 年',
	status2: '0.1.0，2026 年',
	status3: '0.9，2026 年',
	notes1: '不完整：未实现单位表 6–23 和任意单位；CeCILL-B',
	notes2Html: 'MIT；依赖 <code>thiserror</code>；构建时用 <code>roxmltree</code> 读取 XML',
	notes3Html: 'Apache-2.0；面向 FHIRPath；<code>rust_decimal</code>、命令行、WASM；约十几个依赖',
	notes4: 'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only；零依赖；嵌入未经修改的官方表；通过完整的功能测试套件',
	licenseHeading: '许可',
	licenseAlertHeading: 'UCUM 表有自己的许可证',
	licenseBodyHtml:
		'本 crate 的代码采用 MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only 许可。嵌入的 UCUM 表属于 UCUM 作品，版权归 Regenstrief Institute, Inc. 所有，依据 <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> 未经修改地使用。该许可证允许再分发，但不允许该表的修改版或衍生版本。本 crate 从不编辑该表，本网站也不编辑：单位浏览器按 crate 读取的原样显示该表。',
	unitsHeading: 'UCUM 单位',
	unitsIntroHtml:
		'UCUM {version}（修订日期 {date}）中的全部单位原子，由 <code>ucum-rust</code> crate 读取。代码区分大小写；在<em>公制</em>单位前加前缀即可缩放（<code>mg</code>、<code>kPa</code>、<code>uL</code>）。规范列由 crate 计算：一个该单位等于多少 UCUM 基本单位。名称和属性按 UCUM 表原样以英文显示。',
	searchLabel: '按代码、名称、符号或属性搜索单位',
	searchPlaceholder: '搜索：inch、mm[Hg]、pressure…',
	filterKind: '按类别筛选',
	allKinds: '全部类别',
	filterProperty: '按属性筛选',
	allProperties: '全部属性',
	showing: '显示 {n} / {total}',
	kindBase: '基本',
	kindDerived: '导出',
	kindSpecial: '特殊',
	kindArbitrary: '任意',
	unitsTableLabel: 'UCUM 单位原子',
	colCode: '代码',
	colName: '名称',
	colProperty: '属性',
	colKind: '类别',
	colMetric: '公制',
	colDefinition: '定义',
	colCanonicalShort: '规范形式',
	yes: '是',
	no: '否',
	noMatch: '没有匹配的单位。试试名称（如 “liter”）或属性（如 “mass”）。',
	prefixesHeading: '前缀',
	prefixesIntroHtml: '前缀只能用于公制单位。指数同时作用于前缀和单位：<code>cm3</code> 等于 10<sup>−6</sup> m³。',
	prefixesLabel: 'UCUM 前缀',
	colCaseInsensitive: '不区分大小写',
	colSymbol: '符号',
	colValue: '值',
	aboutHeading: '关于这些数据',
	aboutAlertHeading: '转载自 UCUM 表',
	aboutBodyHtml:
		'特殊单位位于非比例标度上，没有规范倍数；任意单位各自构成独立的量纲。各自的处理方式见 crate 的 <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">规范</a>（英文）。'
};

const HI: Partial<Strings> = {
	siteTitle: 'ucum-rust — Rust के लिए UCUM माप इकाइयाँ',
	unitsTitle: 'UCUM इकाइयाँ — ucum-rust',
	metaHome:
		'ucum-rust: Rust के लिए माप की इकाइयों का एकीकृत कोड (UCUM)। इकाई व्यंजकों को पार्स, सत्यापित, मानकीकृत और रूपांतरित करें, विशेष और स्वेच्छ इकाइयों सहित। शून्य निर्भरताएँ।',
	metaUnits:
		'सभी UCUM इकाई परमाणु और उपसर्ग देखें: कोड, नाम, गुण, परिभाषाएँ और मानक रूप, जैसा ucum-rust crate गणना करता है।',
	skipToContent: 'सामग्री पर जाएँ',
	brandTagline: 'Rust के लिए UCUM',
	siteHeader: 'साइट शीर्षलेख',
	siteFooter: 'साइट पादलेख',
	navPrimary: 'मुख्य',
	navOverview: 'अवलोकन',
	navUnits: 'इकाइयाँ',
	navApiDocs: 'API दस्तावेज़',
	pickerTheme: 'रंग थीम',
	pickerTextSize: 'पाठ का आकार',
	pickerShare: 'यह पृष्ठ साझा करें',
	pickerLanguage: 'भाषा',
	shareCopyLink: 'लिंक कॉपी करें',
	shareCopied: 'लिंक कॉपी हो गया',
	shareCopyFailed: 'लिंक कॉपी नहीं हो सका',
	footerLicenseHtml:
		'Crate और साइट का लाइसेंस <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · <a href="https://svelte.dev">SvelteKit</a> और <a href="https://lilydesignsystem.github.io/">Lily Design System</a> से निर्मित',
	footerData:
		'इकाई डेटा: UCUM तालिका, संस्करण {version} (संशोधन {date}), बिना बदलाव के पुनः प्रस्तुत। इसकी लाइसेंस सूचना, मूल अंग्रेज़ी में:',
	footerIndependent:
		'ucum-rust एक स्वतंत्र कार्यान्वयन है। यह Regenstrief Institute, Inc. या The UCUM Organization से संबद्ध नहीं है, और न ही उनके द्वारा समर्थित या प्रमाणित है।',
	projectTags: 'परियोजना टैग',
	tagLanguage: 'भाषा',
	tagStandard: 'मानक',
	tagDependencies: 'निर्भरताएँ',
	tagZeroDependencies: 'शून्य निर्भरताएँ',
	tagLicense: 'लाइसेंस',
	ctaGitHub: 'GitHub पर देखें',
	ctaUnits: 'इकाइयाँ देखें',
	ctaDocs: 'API दस्तावेज़',
	translations: 'अनुवाद:',
	featuresHeading: 'आपको क्या मिलता है',
	statUnits: 'इकाई परमाणु',
	statPrefixes: 'उपसर्ग',
	statSpecial: 'विशेष इकाइयाँ',
	statArbitrary: 'स्वेच्छ इकाइयाँ',
	statDependencies: 'निर्भरताएँ',
	cardTableHeading: 'पूरी, आधिकारिक तालिका',
	cardTableHtml:
		'यह crate आधिकारिक <code>ucum-essence.xml</code> (UCUM {version}, संशोधन {date}) को बाइट-दर-बाइट शामिल करता है, और रनटाइम पर कोई अन्य संशोधन भी लोड कर सकता है।',
	cardConformanceHeading: 'अनुरूपता-परीक्षित',
	cardConformanceHtml:
		'यह UCUM कार्यात्मक परीक्षण सूट का हर मामला पास करता है: 558 सत्यापन मामले, साथ ही प्रदर्शन नाम, रूपांतरण, गुणा और भाग।',
	cardSpecialHeading: 'विशेष इकाइयाँ',
	cardSpecialHtml:
		'गैर-अनुपाती पैमानों वाली इकाइयाँ अपने फलनों के माध्यम से रूपांतरित होती हैं: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> और अन्य बेल इकाइयाँ, तथा और भी। गलत उपयोग, जैसे <code>Cel/s</code>, एक टाइप की गई त्रुटि है।',
	cardArbitraryHeading: 'स्वेच्छ इकाइयाँ',
	cardArbitraryHtml:
		'प्रक्रिया-परिभाषित इकाइयाँ, जैसे <code>[iU]</code> और <code>[CFU]</code>, अलग-अलग आयाम हैं, इसलिए <code>[iU]/L</code> को <code>[iU]/mL</code> में रूपांतरित किया जा सकता है, लेकिन कभी <code>[CFU]</code> में नहीं।',
	cardExactHeading: 'सटीक दशमलव',
	cardExactHtml:
		'दशमलव गुणक बिल्कुल सटीक रूप से जोड़े जाते हैं, इसलिए <code>1 [in_i]</code> ठीक <code>2.54 cm</code> है और <code>1 [ft_i]</code> ठीक <code>12 [in_i]</code> है, बिना फ़्लोटिंग-पॉइंट विचलन के।',
	cardSafeHeading: 'संरचना से सुरक्षित',
	cardSafeHtml:
		'कोई निर्भरता नहीं, कोई <code>unsafe</code> कोड नहीं, और कोई भी इनपुट इसे panic नहीं करा सकता। त्रुटियाँ टाइप की गई होती हैं और समस्या की स्थिति बताती हैं।',
	quickStartHeading: 'त्वरित शुरुआत',
	installLabel: 'इंस्टॉल कमांड',
	installLibrary: 'लाइब्रेरी',
	installCli: 'ucum कमांड-लाइन टूल',
	quickStartLabel: 'Rust त्वरित शुरुआत उदाहरण',
	examplesHeading: 'UCUM किसी व्यंजक को कैसे समझता है',
	examplesIntroHtml:
		'ये स्तंभ crate के <code>ucum</code> प्रोग्राम का आउटपुट हैं, जो साइट बनाते समय तैयार किया जाता है, इसलिए प्रदर्शन नाम और त्रुटि संदेश अंग्रेज़ी में हैं। मानक रूप UCUM की आधार इकाइयों का उपयोग करते हैं, इसलिए द्रव्यमान ग्राम में है और मोल एक शुद्ध संख्या है (6.02214076 × 10<sup>23</sup>)।',
	examplesLabel: 'UCUM व्यंजकों के उदाहरण',
	colExpression: 'व्यंजक',
	colDisplayName: 'प्रदर्शन नाम',
	colCanonical: 'मानक रूप',
	conversionsHeading: 'रूपांतरण',
	conversionsLabel: 'रूपांतरण के उदाहरण',
	colFrom: 'से',
	colTo: 'में',
	colResult: 'परिणाम',
	errorsHeading: 'त्रुटियाँ',
	errorsLabel: 'अमान्य व्यंजकों के उदाहरण',
	colError: 'त्रुटि',
	cliHeading: 'कमांड लाइन',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> से <code>ucum</code> इंस्टॉल होता है, जिसमें ये उप-कमांड हैं: <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> और <code>license</code>।',
	cliLabel: 'कमांड लाइन उदाहरण',
	compareHeading: 'अन्य UCUM crates',
	compareIntroHtml:
		'crates.io पर <code>ucum</code> नाम एक पुराने, आंशिक कार्यान्वयन का है, इसलिए यह crate <code>ucum-rust</code> नाम से प्रकाशित होता है और <code>ucum_rust</code> के रूप में आयात होता है।',
	compareLabel: 'UCUM crates की तुलना',
	colCrate: 'Crate',
	colStatus: 'स्थिति (दिसंबर 2026)',
	colNotes: 'टिप्पणियाँ',
	status1: '0.1.0, अंतिम रिलीज़ 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'आंशिक: इकाई तालिकाएँ 6–23 और स्वेच्छ इकाइयाँ लागू नहीं; CeCILL-B',
	notes2Html: 'MIT; <code>thiserror</code> पर निर्भर; बिल्ड के समय <code>roxmltree</code> से XML पढ़ता है',
	notes3Html: 'Apache-2.0; FHIRPath-केंद्रित; <code>rust_decimal</code>, CLI, WASM; लगभग एक दर्जन निर्भरताएँ',
	notes4: 'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; शून्य निर्भरताएँ; अपरिवर्तित आधिकारिक तालिका शामिल; पूरा कार्यात्मक परीक्षण सूट पास करता है',
	licenseHeading: 'लाइसेंसिंग',
	licenseAlertHeading: 'UCUM तालिका का अपना लाइसेंस है',
	licenseBodyHtml:
		'crate का कोड MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only के अंतर्गत है। शामिल की गई UCUM तालिका UCUM कृति है, जिसका कॉपीराइट Regenstrief Institute, Inc. के पास है, और इसका उपयोग <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> के अंतर्गत बिना बदलाव के किया गया है। यह लाइसेंस पुनर्वितरण की अनुमति देता है, लेकिन तालिका के संशोधित या व्युत्पन्न संस्करणों की नहीं। crate इसे कभी संपादित नहीं करता, और न ही यह साइट: इसका इकाई ब्राउज़र तालिका को वैसे ही दिखाता है जैसे crate उसे पढ़ता है।',
	unitsHeading: 'UCUM इकाइयाँ',
	unitsIntroHtml:
		'UCUM {version} (संशोधन {date}) का हर इकाई परमाणु, जैसा <code>ucum-rust</code> crate उसे पढ़ता है। कोड केस-संवेदनशील हैं; किसी <em>मीट्रिक</em> इकाई को स्केल करने के लिए उपसर्ग लगाएँ (<code>mg</code>, <code>kPa</code>, <code>uL</code>)। मानक स्तंभ crate द्वारा गणना किया जाता है: इकाई की एक मात्रा, UCUM की आधार इकाइयों में। नाम और गुण वैसे ही अंग्रेज़ी में दिखाए गए हैं जैसे UCUM तालिका में हैं।',
	searchLabel: 'कोड, नाम, प्रतीक या गुण से इकाइयाँ खोजें',
	searchPlaceholder: 'खोजें: inch, mm[Hg], pressure…',
	filterKind: 'प्रकार से छाँटें',
	allKinds: 'सभी प्रकार',
	filterProperty: 'गुण से छाँटें',
	allProperties: 'सभी गुण',
	showing: '{total} में से {n} दिखाए जा रहे हैं',
	kindBase: 'आधार',
	kindDerived: 'व्युत्पन्न',
	kindSpecial: 'विशेष',
	kindArbitrary: 'स्वेच्छ',
	unitsTableLabel: 'UCUM इकाई परमाणु',
	colCode: 'कोड',
	colName: 'नाम',
	colProperty: 'गुण',
	colKind: 'प्रकार',
	colMetric: 'मीट्रिक',
	colDefinition: 'परिभाषा',
	colCanonicalShort: 'मानक रूप',
	yes: 'हाँ',
	no: 'नहीं',
	noMatch: 'कोई इकाई नहीं मिली। “liter” जैसा नाम या “mass” जैसा गुण आज़माएँ।',
	prefixesHeading: 'उपसर्ग',
	prefixesIntroHtml:
		'उपसर्ग केवल मीट्रिक इकाइयों पर लागू होते हैं। घातांक दोनों पर लागू होता है: <code>cm3</code> का अर्थ 10<sup>−6</sup> m³ है।',
	prefixesLabel: 'UCUM उपसर्ग',
	colCaseInsensitive: 'केस-असंवेदनशील',
	colSymbol: 'प्रतीक',
	colValue: 'मान',
	aboutHeading: 'इस डेटा के बारे में',
	aboutAlertHeading: 'UCUM तालिका से पुनः प्रस्तुत',
	aboutBodyHtml:
		'विशेष इकाइयाँ गैर-अनुपाती पैमानों पर होती हैं और उनका कोई मानक गुणज नहीं होता; स्वेच्छ इकाइयाँ अपने-अपने आयाम होती हैं। प्रत्येक के साथ कैसा व्यवहार होता है, यह crate के <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">विनिर्देश</a> (अंग्रेज़ी में) में देखें।'
};

const CY: Partial<Strings> = {
	siteTitle: 'ucum-rust — Unedau mesur UCUM ar gyfer Rust',
	unitsTitle: 'Unedau UCUM — ucum-rust',
	metaHome:
		'ucum-rust: y Cod Unedig ar gyfer Unedau Mesur (UCUM) ar gyfer Rust. Dosrannu, dilysu, canoneiddio a throsi mynegiadau unedau, gan gynnwys unedau arbennig a mympwyol. Dim dibyniaethau.',
	metaUnits:
		"Pori holl atomau uned a rhagddodiaid UCUM: codau, enwau, priodweddau, diffiniadau a ffurfiau canonaidd, fel y mae'r crate ucum-rust yn eu cyfrifo.",
	skipToContent: "Neidio i'r cynnwys",
	brandTagline: 'UCUM ar gyfer Rust',
	siteHeader: 'Pennyn y wefan',
	siteFooter: 'Troedyn y wefan',
	navPrimary: 'Prif',
	navOverview: 'Trosolwg',
	navUnits: 'Unedau',
	navApiDocs: 'Dogfennau API',
	pickerTheme: 'Thema lliw',
	pickerTextSize: 'Maint testun',
	pickerShare: "Rhannu'r dudalen hon",
	pickerLanguage: 'Iaith',
	shareCopyLink: 'Copïo dolen',
	shareCopied: "Dolen wedi'i chopïo",
	shareCopyFailed: "Methu copïo'r ddolen",
	footerLicenseHtml:
		'Crate a gwefan dan drwydded <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Wedi\'i hadeiladu gyda <a href="https://svelte.dev">SvelteKit</a> a\'r <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		"Data unedau: tabl UCUM, fersiwn {version} (diwygiad {date}), wedi'i atgynhyrchu heb ei newid. Dyma'i hysbysiad trwydded, yn y Saesneg gwreiddiol:",
	footerIndependent:
		"Gweithrediad annibynnol yw ucum-rust. Nid yw'n gysylltiedig â Regenstrief Institute, Inc. nac â The UCUM Organization, ac nid yw wedi'i gymeradwyo na'i ardystio ganddynt.",
	projectTags: 'Tagiau prosiect',
	tagLanguage: 'Iaith',
	tagStandard: 'Safon',
	tagDependencies: 'Dibyniaethau',
	tagZeroDependencies: 'Dim dibyniaethau',
	tagLicense: 'Trwydded',
	ctaGitHub: 'Gweld ar GitHub',
	ctaUnits: "Pori'r unedau",
	ctaDocs: 'Dogfennau API',
	translations: 'Cyfieithiadau:',
	featuresHeading: 'Beth gewch chi',
	statUnits: 'atom uned',
	statPrefixes: 'rhagddodiad',
	statSpecial: 'uned arbennig',
	statArbitrary: 'uned fympwyol',
	statDependencies: 'dibyniaeth',
	cardTableHeading: 'Y tabl swyddogol, cyflawn',
	cardTableHtml:
		"Mae'r crate yn ymgorffori'r ffeil swyddogol <code>ucum-essence.xml</code> (UCUM {version}, diwygiad {date}) beit am feit, a gall lwytho unrhyw ddiwygiad arall wrth redeg.",
	cardConformanceHeading: "Wedi'i brofi am gydymffurfiaeth",
	cardConformanceHtml:
		"Mae'n pasio pob achos yng nghyfres profion swyddogaethol UCUM: 558 o achosion dilysu, ynghyd ag enwau dangos, trosiadau, lluosi a rhannu.",
	cardSpecialHeading: 'Unedau arbennig',
	cardSpecialHtml:
		"Mae unedau ar raddfeydd anghymarebol yn trosi drwy eu ffwythiannau: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> a'r belau eraill, a mwy. Mae camddefnydd, fel <code>Cel/s</code>, yn wall teipiedig.",
	cardArbitraryHeading: 'Unedau mympwyol',
	cardArbitraryHtml:
		'Mae unedau a ddiffinnir gan weithdrefn, fel <code>[iU]</code> a <code>[CFU]</code>, yn ddimensiynau ar wahân, felly mae <code>[iU]/L</code> yn trosi i <code>[iU]/mL</code> ond byth i <code>[CFU]</code>.',
	cardExactHeading: 'Degolion union',
	cardExactHtml:
		"Caiff ffactorau degol eu cyfuno'n union, felly mae <code>1 [in_i]</code> yn union <code>2.54 cm</code> ac mae <code>1 [ft_i]</code> yn union <code>12 [in_i]</code>, heb ddrifft pwynt arnawf.",
	cardSafeHeading: 'Diogel o ran cynllun',
	cardSafeHtml:
		"Does dim dibyniaethau na chod <code>unsafe</code>, ac ni all unrhyw fewnbwn achosi panig. Mae'r gwallau'n deipiedig ac yn nodi safle'r broblem.",
	quickStartHeading: 'Dechrau cyflym',
	installLabel: 'Gorchmynion gosod',
	installLibrary: 'y llyfrgell',
	installCli: 'yr offeryn llinell orchymyn ucum',
	quickStartLabel: 'Enghraifft dechrau cyflym Rust',
	examplesHeading: 'Beth mae UCUM yn ei wneud o fynegiad',
	examplesIntroHtml:
		"Allbwn rhaglen <code>ucum</code> y crate yw'r colofnau hyn, wedi'i gynhyrchu wrth adeiladu'r wefan, felly mae enwau dangos a negeseuon gwall yn Saesneg. Mae ffurfiau canonaidd yn defnyddio unedau sylfaen UCUM, felly mae màs mewn gramau ac mae'r mol yn rhif pur (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Enghreifftiau o fynegiadau UCUM',
	colExpression: 'Mynegiad',
	colDisplayName: 'Enw dangos',
	colCanonical: 'Ffurf ganonaidd',
	conversionsHeading: 'Trosiadau',
	conversionsLabel: 'Enghreifftiau o drosiadau',
	colFrom: 'O',
	colTo: 'I',
	colResult: 'Canlyniad',
	errorsHeading: 'Gwallau',
	errorsLabel: 'Enghreifftiau o fynegiadau annilys',
	colError: 'Gwall',
	cliHeading: 'Llinell orchymyn',
	cliIntroHtml:
		"Mae <code>cargo install ucum-rust</code> yn gosod <code>ucum</code>, gyda'r is-orchmynion <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> a <code>license</code>.",
	cliLabel: 'Enghreifftiau llinell orchymyn',
	compareHeading: 'Crates UCUM eraill',
	compareIntroHtml:
		"Mae'r enw <code>ucum</code> ar crates.io yn perthyn i weithrediad cynharach, rhannol, felly caiff y crate hwn ei gyhoeddi fel <code>ucum-rust</code> a'i fewnforio fel <code>ucum_rust</code>.",
	compareLabel: "Crates UCUM o'u cymharu",
	colCrate: 'Crate',
	colStatus: 'Statws (Rhag 2026)',
	colNotes: 'Nodiadau',
	status1: '0.1.0, rhyddhawyd ddiwethaf yn 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Rhannol: tablau unedau 6–23 ac unedau mympwyol heb eu gweithredu; CeCILL-B',
	notes2Html: 'MIT; yn dibynnu ar <code>thiserror</code>; yn darllen yr XML gyda <code>roxmltree</code> wrth adeiladu',
	notes3Html: "Apache-2.0; wedi'i anelu at FHIRPath; <code>rust_decimal</code>, CLI, WASM; tua dwsin o ddibyniaethau",
	notes4:
		"MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; dim dibyniaethau; yn ymgorffori'r tabl swyddogol heb ei newid; yn pasio'r gyfres profion swyddogaethol gyfan",
	licenseHeading: 'Trwyddedu',
	licenseAlertHeading: 'Mae gan dabl UCUM ei drwydded ei hun',
	licenseBodyHtml:
		'Mae cod y crate dan drwydded MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Gwaith UCUM yw\'r tabl UCUM sydd wedi\'i ymgorffori, hawlfraint Regenstrief Institute, Inc., ac fe\'i defnyddir heb ei newid o dan y <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, sy\'n caniatáu ailddosbarthu ond nid fersiynau wedi\'u haddasu na fersiynau deilliadol o\'r tabl. Nid yw\'r crate byth yn ei olygu, na\'r wefan hon chwaith: mae ei phorwr unedau yn dangos y tabl fel y mae\'r crate yn ei ddarllen.',
	unitsHeading: 'Unedau UCUM',
	unitsIntroHtml:
		"Pob atom uned yn UCUM {version} (diwygiad {date}), fel y mae'r crate <code>ucum-rust</code> yn eu darllen. Mae codau'n sensitif i briflythrennau; rhowch ragddodiad ar uned <em>fetrig</em> i'w graddio (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Caiff y golofn ganonaidd ei chyfrifo gan y crate: un o'r uned, yn unedau sylfaen UCUM. Dangosir enwau a phriodweddau fel y mae tabl UCUM yn eu rhoi, yn Saesneg.",
	searchLabel: 'Chwilio unedau yn ôl cod, enw, symbol neu briodwedd',
	searchPlaceholder: 'Chwilio: inch, mm[Hg], pressure…',
	filterKind: 'Hidlo yn ôl math',
	allKinds: 'Pob math',
	filterProperty: 'Hidlo yn ôl priodwedd',
	allProperties: 'Pob priodwedd',
	showing: 'Yn dangos {n} o {total}',
	kindBase: 'sylfaen',
	kindDerived: 'deilliedig',
	kindSpecial: 'arbennig',
	kindArbitrary: 'mympwyol',
	unitsTableLabel: 'Atomau uned UCUM',
	colCode: 'Cod',
	colName: 'Enw',
	colProperty: 'Priodwedd',
	colKind: 'Math',
	colMetric: 'Metrig',
	colDefinition: 'Diffiniad',
	colCanonicalShort: 'Canonaidd',
	yes: 'ydy',
	no: 'nac ydy',
	noMatch: 'Dim uned yn cyfateb. Rhowch gynnig ar enw fel “liter” neu briodwedd fel “mass”.',
	prefixesHeading: 'Rhagddodiaid',
	prefixesIntroHtml:
		"Mae rhagddodiaid yn berthnasol i unedau metrig yn unig. Mae'r esbonydd yn berthnasol i'r ddau: mae <code>cm3</code> yn 10<sup>−6</sup> m³.",
	prefixesLabel: 'Rhagddodiaid UCUM',
	colCaseInsensitive: 'Ansensitif i briflythrennau',
	colSymbol: 'Symbol',
	colValue: 'Gwerth',
	aboutHeading: 'Am y data hwn',
	aboutAlertHeading: "Wedi'i atgynhyrchu o dabl UCUM",
	aboutBodyHtml:
		'Mae unedau arbennig ar raddfeydd anghymarebol a does ganddynt ddim lluosrif canonaidd; mae unedau mympwyol yn ddimensiynau ynddynt eu hunain. Gweler <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">manyleb</a> y crate (yn Saesneg) i weld sut y caiff pob un ei drin.'
};

const AR: Partial<Strings> = {
	siteTitle: 'ucum-rust — وحدات القياس UCUM للغة Rust',
	unitsTitle: 'وحدات UCUM — ucum-rust',
	metaHome:
		'ucum-rust: الرمز الموحّد لوحدات القياس (UCUM) للغة Rust. حلّل تعابير الوحدات وتحقّق منها واختزلها إلى صيغتها القانونية وحوّلها، بما في ذلك الوحدات الخاصة والاعتباطية. بلا اعتماديات.',
	metaUnits:
		'تصفّح جميع ذرات الوحدات والبادئات في UCUM: الرموز والأسماء والخصائص والتعريفات والصيغ القانونية، كما تحسبها حزمة ucum-rust.',
	skipToContent: 'انتقل إلى المحتوى',
	brandTagline: 'UCUM للغة Rust',
	siteHeader: 'ترويسة الموقع',
	siteFooter: 'تذييل الموقع',
	navPrimary: 'الرئيسية',
	navOverview: 'نظرة عامة',
	navUnits: 'الوحدات',
	navApiDocs: 'توثيق API',
	pickerTheme: 'سمة الألوان',
	pickerTextSize: 'حجم النص',
	pickerShare: 'شارك هذه الصفحة',
	pickerLanguage: 'اللغة',
	shareCopyLink: 'نسخ الرابط',
	shareCopied: 'نُسخ الرابط',
	shareCopyFailed: 'تعذّر نسخ الرابط',
	footerLicenseHtml:
		'الحزمة والموقع مرخّصان بموجب <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · مبني باستخدام <a href="https://svelte.dev">SvelteKit</a> و<a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'بيانات الوحدات: جدول UCUM، الإصدار {version} (مراجعة {date})، منقول دون تعديل. وهذا إشعار ترخيصه بلغته الإنجليزية الأصلية:',
	footerIndependent:
		'ucum-rust تنفيذ مستقل، وهو غير تابع لـ Regenstrief Institute, Inc. أو The UCUM Organization، وغير معتمد أو مصدَّق منهما.',
	projectTags: 'وسوم المشروع',
	tagLanguage: 'اللغة',
	tagStandard: 'المعيار',
	tagDependencies: 'الاعتماديات',
	tagZeroDependencies: 'بلا اعتماديات',
	tagLicense: 'الترخيص',
	ctaGitHub: 'اعرضها على GitHub',
	ctaUnits: 'تصفّح الوحدات',
	ctaDocs: 'توثيق API',
	translations: 'الترجمات:',
	featuresHeading: 'ما الذي تحصل عليه',
	statUnits: 'ذرة وحدة',
	statPrefixes: 'بادئة',
	statSpecial: 'وحدة خاصة',
	statArbitrary: 'وحدة اعتباطية',
	statDependencies: 'اعتمادية',
	cardTableHeading: 'الجدول الرسمي الكامل',
	cardTableHtml:
		'تضمّن الحزمة الملف الرسمي <code>ucum-essence.xml</code> ‏(UCUM {version}، مراجعة {date}) بايتًا ببايت، ويمكنها تحميل أي مراجعة أخرى وقت التشغيل.',
	cardConformanceHeading: 'مختبَرة للمطابقة',
	cardConformanceHtml:
		'تجتاز كل حالة في مجموعة اختبارات UCUM الوظيفية: 558 حالة تحقّق، إضافة إلى أسماء العرض والتحويلات والضرب والقسمة.',
	cardSpecialHeading: 'الوحدات الخاصة',
	cardSpecialHtml:
		'تُحوَّل الوحدات ذات المقاييس غير النسبية عبر دوالها: <code>Cel</code> و<code>[degF]</code> و<code>[pH]</code> و<code>Np</code> و<code>B[SPL]</code> وسائر وحدات البل، وغيرها. وسوء الاستخدام، مثل <code>Cel/s</code>، خطأ محدَّد النوع.',
	cardArbitraryHeading: 'الوحدات الاعتباطية',
	cardArbitraryHtml:
		'الوحدات المعرَّفة بإجراء، مثل <code>[iU]</code> و<code>[CFU]</code>، أبعاد منفصلة، لذا تتحوّل <code>[iU]/L</code> إلى <code>[iU]/mL</code> لكن لا تتحوّل أبدًا إلى <code>[CFU]</code>.',
	cardExactHeading: 'أعداد عشرية دقيقة',
	cardExactHtml:
		'تُجمع العوامل العشرية بدقة تامة، فتساوي <code>1 [in_i]</code> تمامًا <code>2.54 cm</code>، وتساوي <code>1 [ft_i]</code> تمامًا <code>12 [in_i]</code>، من دون انحراف الفاصلة العائمة.',
	cardSafeHeading: 'آمنة بالتصميم',
	cardSafeHtml:
		'لا اعتماديات ولا شيفرة <code>unsafe</code>، ولا يمكن لأي مُدخَل أن يسبّب انهيارها (panic). الأخطاء محدَّدة النوع وتبيّن موضع المشكلة.',
	quickStartHeading: 'البدء السريع',
	installLabel: 'أوامر التثبيت',
	installLibrary: 'المكتبة',
	installCli: 'أداة سطر الأوامر ucum',
	quickStartLabel: 'مثال البدء السريع بلغة Rust',
	examplesHeading: 'كيف يفهم UCUM التعبير',
	examplesIntroHtml:
		'هذه الأعمدة هي مخرجات البرنامج <code>ucum</code> من الحزمة، وتُولَّد عند بناء الموقع، لذا تظهر أسماء العرض ورسائل الخطأ بالإنجليزية. تستخدم الصيغ القانونية الوحدات الأساسية في UCUM، فتُقاس الكتلة بالغرام والمول عدد مجرّد (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'أمثلة على تعابير UCUM',
	colExpression: 'التعبير',
	colDisplayName: 'اسم العرض',
	colCanonical: 'الصيغة القانونية',
	conversionsHeading: 'التحويلات',
	conversionsLabel: 'أمثلة على التحويلات',
	colFrom: 'من',
	colTo: 'إلى',
	colResult: 'النتيجة',
	errorsHeading: 'الأخطاء',
	errorsLabel: 'أمثلة على تعابير غير صالحة',
	colError: 'الخطأ',
	cliHeading: 'سطر الأوامر',
	cliIntroHtml:
		'يثبّت الأمر <code>cargo install ucum-rust</code> البرنامج <code>ucum</code>، مع الأوامر الفرعية <code>validate</code> و<code>convert</code> و<code>canonical</code> و<code>commensurable</code> و<code>display</code> و<code>info</code> و<code>search</code> و<code>table</code> و<code>license</code>.',
	cliLabel: 'أمثلة سطر الأوامر',
	compareHeading: 'حزم UCUM الأخرى',
	compareIntroHtml:
		'الاسم <code>ucum</code> على crates.io يعود إلى تنفيذ سابق وجزئي، لذا تُنشر هذه الحزمة باسم <code>ucum-rust</code> وتُستورد باسم <code>ucum_rust</code>.',
	compareLabel: 'مقارنة حزم UCUM',
	colCrate: 'الحزمة',
	colStatus: 'الحالة (ديسمبر 2026)',
	colNotes: 'ملاحظات',
	status1: '0.1.0، آخر إصدار في 2020',
	status2: '0.1.0، 2026',
	status3: '0.9، 2026',
	notes1: 'جزئية: جداول الوحدات 6–23 والوحدات الاعتباطية غير منفَّذة؛ CeCILL-B',
	notes2Html: 'MIT؛ تعتمد على <code>thiserror</code>؛ تقرأ XML باستخدام <code>roxmltree</code> وقت البناء',
	notes3Html: 'Apache-2.0؛ موجّهة إلى FHIRPath؛ <code>rust_decimal</code> وسطر أوامر وWASM؛ نحو اثنتي عشرة اعتمادية',
	notes4: 'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only؛ بلا اعتماديات؛ تضمّن الجدول الرسمي دون تعديل؛ تجتاز مجموعة الاختبارات الوظيفية كاملة',
	licenseHeading: 'الترخيص',
	licenseAlertHeading: 'لجدول UCUM ترخيصه الخاص',
	licenseBodyHtml:
		'شيفرة الحزمة مرخّصة بموجب MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. أما جدول UCUM المضمَّن فهو عمل UCUM، وحقوقه محفوظة لـ Regenstrief Institute, Inc.، ويُستخدم دون تعديل بموجب <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>، التي تسمح بإعادة التوزيع لكنها لا تسمح بنسخ معدَّلة أو مشتقة من الجدول. لا تعدّل الحزمة الجدول أبدًا، ولا يعدّله هذا الموقع: إذ يعرض متصفّح الوحدات الجدول كما تقرؤه الحزمة.',
	unitsHeading: 'وحدات UCUM',
	unitsIntroHtml:
		'كل ذرات الوحدات في UCUM {version} (مراجعة {date})، كما تقرؤها حزمة <code>ucum-rust</code>. الرموز حساسة لحالة الأحرف؛ أضِف بادئة إلى وحدة <em>مترية</em> لتغيير مقياسها (<code>mg</code> و<code>kPa</code> و<code>uL</code>). تحسب الحزمة العمود القانوني: واحد من الوحدة، بالوحدات الأساسية في UCUM. تظهر الأسماء والخصائص كما يوردها جدول UCUM، بالإنجليزية.',
	searchLabel: 'ابحث في الوحدات بالرمز أو الاسم أو الرمز المطبوع أو الخاصية',
	searchPlaceholder: 'ابحث: inch، mm[Hg]، pressure…',
	filterKind: 'التصفية حسب النوع',
	allKinds: 'كل الأنواع',
	filterProperty: 'التصفية حسب الخاصية',
	allProperties: 'كل الخصائص',
	showing: 'عرض {n} من {total}',
	kindBase: 'أساسية',
	kindDerived: 'مشتقة',
	kindSpecial: 'خاصة',
	kindArbitrary: 'اعتباطية',
	unitsTableLabel: 'ذرات وحدات UCUM',
	colCode: 'الرمز',
	colName: 'الاسم',
	colProperty: 'الخاصية',
	colKind: 'النوع',
	colMetric: 'مترية',
	colDefinition: 'التعريف',
	colCanonicalShort: 'القانونية',
	yes: 'نعم',
	no: 'لا',
	noMatch: 'لا توجد وحدة مطابقة. جرّب اسمًا مثل “liter” أو خاصية مثل “mass”.',
	prefixesHeading: 'البادئات',
	prefixesIntroHtml:
		'تنطبق البادئات على الوحدات المترية فقط. وينطبق الأس على كليهما: <code>cm3</code> تساوي 10<sup>−6</sup> m³.',
	prefixesLabel: 'بادئات UCUM',
	colCaseInsensitive: 'غير حساس لحالة الأحرف',
	colSymbol: 'الرمز المطبوع',
	colValue: 'القيمة',
	aboutHeading: 'عن هذه البيانات',
	aboutAlertHeading: 'منقول من جدول UCUM',
	aboutBodyHtml:
		'الوحدات الخاصة ذات مقاييس غير نسبية وليس لها مضاعف قانوني؛ والوحدات الاعتباطية أبعاد قائمة بذاتها. راجع <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">مواصفة</a> الحزمة (بالإنجليزية) لمعرفة كيفية معاملة كلٍّ منها.'
};

const ES: Partial<Strings> = {
	siteTitle: 'ucum-rust — unidades de medida UCUM para Rust',
	unitsTitle: 'Unidades UCUM — ucum-rust',
	metaHome:
		'ucum-rust: el Código Unificado para Unidades de Medida (UCUM) para Rust. Analiza, valida, canonicaliza y convierte expresiones de unidades, incluidas las unidades especiales y arbitrarias. Cero dependencias.',
	metaUnits:
		'Explora todos los átomos de unidad y prefijos de UCUM: códigos, nombres, propiedades, definiciones y formas canónicas, tal como las calcula el crate ucum-rust.',
	skipToContent: 'Saltar al contenido',
	brandTagline: 'UCUM para Rust',
	siteHeader: 'Encabezado del sitio',
	siteFooter: 'Pie del sitio',
	navPrimary: 'Principal',
	navOverview: 'Resumen',
	navUnits: 'Unidades',
	navApiDocs: 'Documentación de la API',
	pickerTheme: 'Tema de color',
	pickerTextSize: 'Tamaño del texto',
	pickerShare: 'Compartir esta página',
	pickerLanguage: 'Idioma',
	shareCopyLink: 'Copiar enlace',
	shareCopied: 'Enlace copiado',
	shareCopyFailed: 'No se pudo copiar el enlace',
	footerLicenseHtml:
		'Crate y sitio con licencia <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Creado con <a href="https://svelte.dev">SvelteKit</a> y el <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Datos de unidades: la tabla UCUM, versión {version} (revisión {date}), reproducida sin modificar. Su aviso de licencia, en el inglés original:',
	footerIndependent:
		'ucum-rust es una implementación independiente. No está afiliada a Regenstrief Institute, Inc. ni a The UCUM Organization, ni cuenta con su respaldo o certificación.',

	// Home page
	projectTags: 'Etiquetas del proyecto',
	tagLanguage: 'Lenguaje',
	tagStandard: 'Estándar',
	tagDependencies: 'Dependencias',
	tagZeroDependencies: 'Cero dependencias',
	tagLicense: 'Licencia',
	ctaGitHub: 'Ver en GitHub',
	ctaUnits: 'Explorar las unidades',
	ctaDocs: 'Documentación de la API',
	translations: 'Traducciones:',
	featuresHeading: 'Lo que obtienes',
	statUnits: 'átomos de unidad',
	statPrefixes: 'prefijos',
	statSpecial: 'unidades especiales',
	statArbitrary: 'unidades arbitrarias',
	statDependencies: 'dependencias',
	cardTableHeading: 'La tabla oficial y completa',
	cardTableHtml:
		'El crate incluye el <code>ucum-essence.xml</code> oficial (UCUM {version}, revisión {date}) byte por byte, y puede cargar cualquier otra revisión en tiempo de ejecución.',
	cardConformanceHeading: 'Probada en conformidad',
	cardConformanceHtml:
		'Pasa todos los casos de la suite funcional de pruebas de UCUM: 558 casos de validación, además de nombres para mostrar, conversiones, multiplicación y división.',
	cardSpecialHeading: 'Unidades especiales',
	cardSpecialHtml:
		'Las unidades de escalas no proporcionales se convierten mediante sus funciones: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> y los demás belios, entre otras. El mal uso, como <code>Cel/s</code>, es un error tipado.',
	cardArbitraryHeading: 'Unidades arbitrarias',
	cardArbitraryHtml:
		'Las unidades definidas por un procedimiento, como <code>[iU]</code> y <code>[CFU]</code>, son dimensiones separadas, así que <code>[iU]/L</code> se convierte a <code>[iU]/mL</code>, pero nunca a <code>[CFU]</code>.',
	cardExactHeading: 'Decimales exactos',
	cardExactHtml:
		'Los factores decimales se combinan de forma exacta, así que <code>1 [in_i]</code> es exactamente <code>2.54 cm</code> y <code>1 [ft_i]</code> es exactamente <code>12 [in_i]</code>, sin desvíos de coma flotante.',
	cardSafeHeading: 'Segura por construcción',
	cardSafeHtml:
		'No hay dependencias ni código <code>unsafe</code>, y ninguna entrada puede provocar un pánico (panic). Los errores son tipados e indican la posición del problema.',
	quickStartHeading: 'Inicio rápido',
	installLabel: 'Comandos de instalación',
	installLibrary: 'la biblioteca',
	installCli: 'la herramienta de línea de comandos ucum',
	quickStartLabel: 'Ejemplo de inicio rápido en Rust',
	examplesHeading: 'Cómo interpreta UCUM una expresión',
	examplesIntroHtml:
		'Estas columnas son la salida del binario <code>ucum</code> del crate, generada al construir el sitio, por lo que los nombres para mostrar y los mensajes de error están en inglés. Las formas canónicas usan las unidades base de UCUM, así que la masa va en gramos y el mol es un número puro (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Expresiones UCUM de ejemplo',
	colExpression: 'Expresión',
	colDisplayName: 'Nombre para mostrar',
	colCanonical: 'Forma canónica',
	conversionsHeading: 'Conversiones',
	conversionsLabel: 'Conversiones de ejemplo',
	colFrom: 'De',
	colTo: 'A',
	colResult: 'Resultado',
	errorsHeading: 'Errores',
	errorsLabel: 'Expresiones no válidas de ejemplo',
	colError: 'Error',
	cliHeading: 'Línea de comandos',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> instala <code>ucum</code>, con los subcomandos <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> y <code>license</code>.',
	cliLabel: 'Ejemplos de línea de comandos',
	compareHeading: 'Otros crates de UCUM',
	compareIntroHtml:
		'El nombre <code>ucum</code> en crates.io pertenece a una implementación anterior y parcial, por lo que este crate se publica como <code>ucum-rust</code> y se importa como <code>ucum_rust</code>.',
	compareLabel: 'Comparación de crates de UCUM',
	colCrate: 'Crate',
	colStatus: 'Estado (dic. 2026)',
	colNotes: 'Notas',
	status1: '0.1.0, última versión en 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Parcial: las tablas de unidades 6–23 y las unidades arbitrarias no están implementadas; CeCILL-B',
	notes2Html: 'MIT; depende de <code>thiserror</code>; lee el XML con <code>roxmltree</code> en tiempo de compilación',
	notes3Html:
		'Apache-2.0; orientado a FHIRPath; <code>rust_decimal</code>, CLI, WASM; una docena de dependencias',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; cero dependencias; incluye la tabla oficial sin modificar; pasa la suite funcional completa',
	licenseHeading: 'Licencias',
	licenseAlertHeading: 'La tabla UCUM tiene su propia licencia',
	licenseBodyHtml:
		'El código del crate es MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. La tabla UCUM incluida es la obra UCUM (UCUM Work), con copyright de Regenstrief Institute, Inc., y se usa sin modificar bajo la <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, que permite la redistribución pero no las versiones modificadas o derivadas de la tabla. El crate nunca la edita, y este sitio tampoco: su explorador de unidades muestra la tabla tal como la lee el crate.',

	// Units page
	unitsHeading: 'Unidades UCUM',
	unitsIntroHtml:
		'Todos los átomos de unidad de UCUM {version} (revisión {date}), tal como los lee el crate <code>ucum-rust</code>. Los códigos distinguen mayúsculas y minúsculas; antepón un prefijo a una unidad <em>métrica</em> para escalarla (<code>mg</code>, <code>kPa</code>, <code>uL</code>). La columna canónica la calcula el crate: uno de la unidad, en las unidades base de UCUM. Los nombres y las propiedades se muestran como los da la tabla UCUM, en inglés.',
	searchLabel: 'Buscar unidades por código, nombre, símbolo o propiedad',
	searchPlaceholder: 'Buscar: inch, mm[Hg], pressure…',
	filterKind: 'Filtrar por tipo',
	allKinds: 'Todos los tipos',
	filterProperty: 'Filtrar por propiedad',
	allProperties: 'Todas las propiedades',
	showing: 'Mostrando {n} de {total}',
	kindBase: 'base',
	kindDerived: 'derivada',
	kindSpecial: 'especial',
	kindArbitrary: 'arbitraria',
	unitsTableLabel: 'Átomos de unidad UCUM',
	colCode: 'Código',
	colName: 'Nombre',
	colProperty: 'Propiedad',
	colKind: 'Tipo',
	colMetric: 'Métrica',
	colDefinition: 'Definición',
	colCanonicalShort: 'Canónica',
	yes: 'sí',
	no: 'no',
	noMatch: 'Ninguna unidad coincide. Prueba con un nombre como “liter” o una propiedad como “mass”.',
	prefixesHeading: 'Prefijos',
	prefixesIntroHtml:
		'Los prefijos solo se aplican a las unidades métricas. El exponente se aplica a ambos: <code>cm3</code> es 10<sup>−6</sup> m³.',
	prefixesLabel: 'Prefijos UCUM',
	colCaseInsensitive: 'Sin distinguir mayúsculas',
	colSymbol: 'Símbolo',
	colValue: 'Valor',
	aboutHeading: 'Acerca de estos datos',
	aboutAlertHeading: 'Reproducido de la tabla UCUM',
	aboutBodyHtml:
		'Las unidades especiales están en escalas no proporcionales y no tienen múltiplo canónico; las unidades arbitrarias son dimensiones propias. Consulta la <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">especificación</a> del crate (en inglés) para ver cómo se trata cada una.'
};

// Spain: only the keys whose wording differs from Latin-American Spanish.
const ES_ES: Partial<Strings> = {
	cardTableHtml:
		'El crate incluye el fichero oficial <code>ucum-essence.xml</code> (UCUM {version}, revisión {date}) byte por byte, y puede cargar cualquier otra revisión en tiempo de ejecución.',
	cardSafeHtml:
		'No hay dependencias ni código <code>unsafe</code>, y ninguna entrada puede hacer que entre en pánico (panic). Los errores son tipados e indican la posición del problema.'
};

const FR: Partial<Strings> = {
	siteTitle:
		'ucum-rust — unités de mesure UCUM pour Rust',
	unitsTitle:
		'Unités UCUM — ucum-rust',
	metaHome:
		'ucum-rust : le code unifié pour les unités de mesure (UCUM) pour Rust. Analysez, validez, canonisez et convertissez des expressions d\'unités, y compris les unités spéciales et arbitraires. Zéro dépendance.',
	metaUnits:
		'Parcourez tous les atomes d\'unités et préfixes UCUM : codes, noms, propriétés, définitions et formes canoniques, tels que les calcule la crate ucum-rust.',
	skipToContent:
		'Aller au contenu',
	brandTagline:
		'UCUM pour Rust',
	siteHeader:
		'En-tête du site',
	siteFooter:
		'Pied de page du site',
	navPrimary:
		'Principale',
	navOverview:
		'Vue d\'ensemble',
	navUnits:
		'Unités',
	navApiDocs:
		'Documentation de l\'API',
	pickerTheme:
		'Thème de couleurs',
	pickerTextSize:
		'Taille du texte',
	pickerShare:
		'Partager cette page',
	pickerLanguage:
		'Langue',
	shareCopyLink:
		'Copier le lien',
	shareCopied:
		'Lien copié',
	shareCopyFailed:
		'Impossible de copier le lien',
	footerLicenseHtml:
		'Crate et site sous licence <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Réalisé avec <a href="https://svelte.dev">SvelteKit</a> et le <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Données des unités : la table UCUM, version {version} (révision du {date}), reproduite sans modification. Son avis de licence, dans l\'original anglais :',
	footerIndependent:
		'ucum-rust est une implémentation indépendante. Elle n\'est ni affiliée à Regenstrief Institute, Inc. ou à The UCUM Organization, ni approuvée ni certifiée par ceux-ci.',
	projectTags:
		'Étiquettes du projet',
	tagLanguage:
		'Langage',
	tagStandard:
		'Norme',
	tagDependencies:
		'Dépendances',
	tagZeroDependencies:
		'Zéro dépendance',
	tagLicense:
		'Licence',
	ctaGitHub:
		'Voir sur GitHub',
	ctaUnits:
		'Parcourir les unités',
	ctaDocs:
		'Documentation de l\'API',
	translations:
		'Traductions :',
	featuresHeading:
		'Ce que vous obtenez',
	statUnits:
		'atomes d\'unités',
	statPrefixes:
		'préfixes',
	statSpecial:
		'unités spéciales',
	statArbitrary:
		'unités arbitraires',
	statDependencies:
		'dépendances',
	cardTableHeading:
		'La table officielle complète',
	cardTableHtml:
		'La crate intègre le fichier officiel <code>ucum-essence.xml</code> (UCUM {version}, révision du {date}) octet pour octet, et peut charger n\'importe quelle autre révision à l\'exécution.',
	cardConformanceHeading:
		'Testée pour la conformité',
	cardConformanceHtml:
		'Elle réussit tous les cas de la suite de tests fonctionnels d\'UCUM : 558 cas de validation, ainsi que les noms d\'affichage, les conversions, la multiplication et la division.',
	cardSpecialHeading:
		'Unités spéciales',
	cardSpecialHtml:
		'Les unités sur des échelles non proportionnelles se convertissent par leurs fonctions : <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> et les autres bels, etc. Une mauvaise utilisation, comme <code>Cel/s</code>, produit une erreur typée.',
	cardArbitraryHeading:
		'Unités arbitraires',
	cardArbitraryHtml:
		'Les unités définies par une procédure, comme <code>[iU]</code> et <code>[CFU]</code>, sont des dimensions distinctes : <code>[iU]/L</code> se convertit donc en <code>[iU]/mL</code>, mais jamais en <code>[CFU]</code>.',
	cardExactHeading:
		'Décimaux exacts',
	cardExactHtml:
		'Les facteurs décimaux sont combinés exactement : <code>1 [in_i]</code> vaut exactement <code>2.54 cm</code> et <code>1 [ft_i]</code> vaut exactement <code>12 [in_i]</code>, sans dérive de virgule flottante.',
	cardSafeHeading:
		'Sûre par construction',
	cardSafeHtml:
		'Aucune dépendance, aucun code <code>unsafe</code>, et aucune entrée ne peut provoquer de panique. Les erreurs sont typées et indiquent la position du problème.',
	quickStartHeading:
		'Démarrage rapide',
	installLabel:
		'Commandes d\'installation',
	installLibrary:
		'la bibliothèque',
	installCli:
		'l\'outil en ligne de commande ucum',
	quickStartLabel:
		'Exemple de démarrage rapide en Rust',
	examplesHeading:
		'Ce qu\'UCUM comprend d\'une expression',
	examplesIntroHtml:
		'Ces colonnes sont la sortie du binaire <code>ucum</code> de la crate, générée lors de la construction du site ; les noms d\'affichage et les messages d\'erreur sont donc en anglais. Les formes canoniques utilisent les unités de base d\'UCUM : la masse est donc en grammes et la mole est un nombre pur (6.02214076 × 10<sup>23</sup>).',
	examplesLabel:
		'Exemples d\'expressions UCUM',
	colExpression:
		'Expression',
	colDisplayName:
		'Nom d\'affichage',
	colCanonical:
		'Forme canonique',
	conversionsHeading:
		'Conversions',
	conversionsLabel:
		'Exemples de conversions',
	colFrom:
		'De',
	colTo:
		'Vers',
	colResult:
		'Résultat',
	errorsHeading:
		'Erreurs',
	errorsLabel:
		'Exemples d\'expressions invalides',
	colError:
		'Erreur',
	cliHeading:
		'Ligne de commande',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installe <code>ucum</code>, avec les sous-commandes <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> et <code>license</code>.',
	cliLabel:
		'Exemples en ligne de commande',
	compareHeading:
		'Autres crates UCUM',
	compareIntroHtml:
		'Le nom <code>ucum</code> sur crates.io appartient à une implémentation antérieure et partielle ; cette crate est donc publiée sous le nom <code>ucum-rust</code> et s\'importe sous le nom <code>ucum_rust</code>.',
	compareLabel:
		'Comparaison des crates UCUM',
	colCrate:
		'Crate',
	colStatus:
		'État (déc. 2026)',
	colNotes:
		'Remarques',
	status1:
		'0.1.0, dernière publication en 2020',
	status2:
		'0.1.0, 2026',
	status3:
		'0.9, 2026',
	notes1:
		'Partielle : tables d\'unités 6–23 et unités arbitraires non implémentées ; CeCILL-B',
	notes2Html:
		'MIT ; dépend de <code>thiserror</code> ; lit le XML avec <code>roxmltree</code> à la compilation',
	notes3Html:
		'Apache-2.0 ; orientée FHIRPath ; <code>rust_decimal</code>, CLI, WASM ; une douzaine de dépendances environ',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only ; zéro dépendance ; intègre la table officielle non modifiée ; réussit toute la suite de tests fonctionnels',
	licenseHeading:
		'Licences',
	licenseAlertHeading:
		'La table UCUM a sa propre licence',
	licenseBodyHtml:
		'Le code de la crate est sous licence MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. La table UCUM intégrée est l\'œuvre UCUM (UCUM Work), protégée par le droit d\'auteur de Regenstrief Institute, Inc., et utilisée sans modification en vertu de la <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, qui autorise la redistribution mais interdit les versions modifiées ou dérivées de la table. La crate ne la modifie jamais, pas plus que ce site, dont le navigateur d\'unités affiche la table telle que la crate la lit.',
	unitsHeading:
		'Unités UCUM',
	unitsIntroHtml:
		'Tous les atomes d\'unités d\'UCUM {version} (révision du {date}), tels que la crate <code>ucum-rust</code> les lit. Les codes distinguent les majuscules des minuscules ; faites précéder une unité <em>métrique</em> d\'un préfixe pour la mettre à l\'échelle (<code>mg</code>, <code>kPa</code>, <code>uL</code>). La colonne canonique est calculée par la crate : celle d\'une unité, exprimée en unités de base d\'UCUM. Les noms et les propriétés sont affichés tels que la table UCUM les donne, en anglais.',
	searchLabel:
		'Rechercher des unités par code, nom, symbole ou propriété',
	searchPlaceholder:
		'Rechercher : inch, mm[Hg], pressure…',
	filterKind:
		'Filtrer par genre',
	allKinds:
		'Tous les genres',
	filterProperty:
		'Filtrer par propriété',
	allProperties:
		'Toutes les propriétés',
	showing:
		'{n} affichées sur {total}',
	kindBase:
		'de base',
	kindDerived:
		'dérivée',
	kindSpecial:
		'spéciale',
	kindArbitrary:
		'arbitraire',
	unitsTableLabel:
		'Atomes d\'unités UCUM',
	colCode:
		'Code',
	colName:
		'Nom',
	colProperty:
		'Propriété',
	colKind:
		'Genre',
	colMetric:
		'Métrique',
	colDefinition:
		'Définition',
	colCanonicalShort:
		'Canonique',
	yes:
		'oui',
	no:
		'non',
	noMatch:
		'Aucune unité ne correspond. Essayez un nom comme « liter » ou une propriété comme « mass ».',
	prefixesHeading:
		'Préfixes',
	prefixesIntroHtml:
		'Les préfixes ne s\'appliquent qu\'aux unités métriques. L\'exposant s\'applique aux deux : <code>cm3</code> vaut 10<sup>−6</sup> m³.',
	prefixesLabel:
		'Préfixes UCUM',
	colCaseInsensitive:
		'Insensible à la casse',
	colSymbol:
		'Symbole',
	colValue:
		'Valeur',
	aboutHeading:
		'À propos de ces données',
	aboutAlertHeading:
		'Reproduit à partir de la table UCUM',
	aboutBodyHtml:
		'Les unités spéciales sont sur des échelles non proportionnelles et n\'ont pas de multiple canonique ; les unités arbitraires sont des dimensions à part entière. Consultez la <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spécification</a> de la crate pour savoir comment chacune est traitée.'
};

const FR_CA: Partial<Strings> = {
	metaHome:
		'ucum-rust : le code unifié pour les unités de mesure (UCUM) pour Rust. Analysez, validez, canonisez et convertissez des expressions d\'unités, y compris les unités spéciales et arbitraires. Aucune dépendance.',
	tagZeroDependencies:
		'Aucune dépendance',
	colStatus:
		'État (décembre 2026)'
};

const RU: Partial<Strings> = {
	siteTitle: 'ucum-rust — единицы измерения UCUM для Rust',
	unitsTitle: 'Единицы UCUM — ucum-rust',
	metaHome:
		'ucum-rust: Унифицированный код единиц измерения (UCUM) для Rust. Разбирайте, проверяйте, приводите к канонической форме и преобразуйте выражения единиц, включая специальные и условные единицы. Ноль зависимостей.',
	metaUnits:
		'Просмотр всех атомов единиц и приставок UCUM: коды, названия, свойства, определения и канонические формы, вычисленные крейтом ucum-rust.',
	skipToContent: 'Перейти к содержимому',
	brandTagline: 'UCUM для Rust',
	siteHeader: 'Шапка сайта',
	siteFooter: 'Подвал сайта',
	navPrimary: 'Основная',
	navOverview: 'Обзор',
	navUnits: 'Единицы',
	navApiDocs: 'Документация API',
	pickerTheme: 'Цветовая тема',
	pickerTextSize: 'Размер текста',
	pickerShare: 'Поделиться страницей',
	pickerLanguage: 'Язык',
	shareCopyLink: 'Копировать ссылку',
	shareCopied: 'Ссылка скопирована',
	shareCopyFailed: 'Не удалось скопировать ссылку',
	footerLicenseHtml:
		'Крейт и сайт распространяются на условиях <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Создано с помощью <a href="https://svelte.dev">SvelteKit</a> и <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Данные единиц: таблица UCUM, версия {version} (редакция {date}), воспроизведена без изменений. Её лицензионное уведомление в оригинале на английском:',
	footerIndependent:
		'ucum-rust — независимая реализация. Она не связана с Regenstrief Institute, Inc. или The UCUM Organization, не одобрена и не сертифицирована ими.',

	// Home page
	projectTags: 'Теги проекта',
	tagLanguage: 'Язык',
	tagStandard: 'Стандарт',
	tagDependencies: 'Зависимости',
	tagZeroDependencies: 'Ноль зависимостей',
	tagLicense: 'Лицензия',
	ctaGitHub: 'Открыть на GitHub',
	ctaUnits: 'Просмотреть единицы',
	ctaDocs: 'Документация API',
	translations: 'Переводы:',
	featuresHeading: 'Что вы получаете',
	statUnits: 'атомов единиц',
	statPrefixes: 'приставки',
	statSpecial: 'специальных единиц',
	statArbitrary: 'условных единиц',
	statDependencies: 'зависимостей',
	cardTableHeading: 'Полная официальная таблица',
	cardTableHtml:
		'Крейт встраивает официальный <code>ucum-essence.xml</code> (UCUM {version}, редакция {date}) байт в байт и может во время выполнения загрузить любую другую редакцию.',
	cardConformanceHeading: 'Проверено на соответствие',
	cardConformanceHtml:
		'Проходит все случаи функционального тестового набора UCUM: 558 случаев проверки, а также отображаемые названия, преобразования, умножение и деление.',
	cardSpecialHeading: 'Специальные единицы',
	cardSpecialHtml:
		'Единицы на неотносительных шкалах преобразуются через свои функции: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> и другие белы, и не только. Неверное использование, например <code>Cel/s</code>, — типизированная ошибка.',
	cardArbitraryHeading: 'Условные единицы',
	cardArbitraryHtml:
		'Единицы, определяемые процедурой, такие как <code>[iU]</code> и <code>[CFU]</code>, — отдельные размерности, поэтому <code>[iU]/L</code> преобразуется в <code>[iU]/mL</code>, но никогда не в <code>[CFU]</code>.',
	cardExactHeading: 'Точные десятичные дроби',
	cardExactHtml:
		'Десятичные множители объединяются точно, поэтому <code>1 [in_i]</code> — это ровно <code>2.54 cm</code>, а <code>1 [ft_i]</code> — ровно <code>12 [in_i]</code>, без накопления погрешности чисел с плавающей запятой.',
	cardSafeHeading: 'Безопасность по построению',
	cardSafeHtml:
		'Нет зависимостей и нет кода <code>unsafe</code>, и никакие входные данные не могут вызвать панику. Ошибки типизированы и указывают позицию проблемы.',
	quickStartHeading: 'Быстрый старт',
	installLabel: 'Команды установки',
	installLibrary: 'библиотека',
	installCli: 'утилита командной строки ucum',
	quickStartLabel: 'Пример быстрого старта на Rust',
	examplesHeading: 'Как UCUM понимает выражение',
	examplesIntroHtml:
		'Эти столбцы — вывод бинарного файла <code>ucum</code> из крейта, сформированный при сборке сайта, поэтому отображаемые названия и сообщения об ошибках на английском. Канонические формы используют базовые единицы UCUM, поэтому масса выражается в граммах, а моль — чистое число (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Примеры выражений UCUM',
	colExpression: 'Выражение',
	colDisplayName: 'Отображаемое название',
	colCanonical: 'Каноническая форма',
	conversionsHeading: 'Преобразования',
	conversionsLabel: 'Примеры преобразований',
	colFrom: 'Из',
	colTo: 'В',
	colResult: 'Результат',
	errorsHeading: 'Ошибки',
	errorsLabel: 'Примеры недопустимых выражений',
	colError: 'Ошибка',
	cliHeading: 'Командная строка',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> устанавливает <code>ucum</code> с подкомандами <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> и <code>license</code>.',
	cliLabel: 'Примеры командной строки',
	compareHeading: 'Другие крейты UCUM',
	compareIntroHtml:
		'Имя <code>ucum</code> на crates.io принадлежит более ранней частичной реализации, поэтому этот крейт опубликован как <code>ucum-rust</code>, а импортируется как <code>ucum_rust</code>.',
	compareLabel: 'Сравнение крейтов UCUM',
	colCrate: 'Крейт',
	colStatus: 'Состояние (дек. 2026)',
	colNotes: 'Примечания',
	status1: '0.1.0, последний выпуск в 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Частичная: таблицы единиц 6–23 и условные единицы не реализованы; CeCILL-B',
	notes2Html: 'MIT; зависит от <code>thiserror</code>; читает XML через <code>roxmltree</code> во время сборки',
	notes3Html:
		'Apache-2.0; ориентирована на FHIRPath; <code>rust_decimal</code>, CLI, WASM; около дюжины зависимостей',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; ноль зависимостей; встраивает неизменённую официальную таблицу; проходит полный функциональный тестовый набор',
	licenseHeading: 'Лицензирование',
	licenseAlertHeading: 'У таблицы UCUM своя лицензия',
	licenseBodyHtml:
		'Код крейта распространяется на условиях MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Встроенная таблица UCUM — это UCUM Work, авторские права принадлежат Regenstrief Institute, Inc.; она используется без изменений на условиях <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, которая допускает распространение, но не изменённые или производные версии таблицы. Крейт никогда её не изменяет, как и этот сайт, чей обозреватель единиц показывает таблицу в том виде, в каком её читает крейт.',

	// Units page
	unitsHeading: 'Единицы UCUM',
	unitsIntroHtml:
		'Все атомы единиц UCUM {version} (редакция {date}) в том виде, в каком их читает крейт <code>ucum-rust</code>. Коды чувствительны к регистру; добавьте приставку к <em>метрической</em> единице, чтобы изменить масштаб (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Столбец канонической формы вычисляется крейтом: одна такая единица в базовых единицах UCUM. Названия и свойства показаны так, как их даёт таблица UCUM, на английском.',
	searchLabel: 'Поиск единиц по коду, названию, символу или свойству',
	searchPlaceholder: 'Поиск: inch, mm[Hg], pressure…',
	filterKind: 'Фильтр по виду',
	allKinds: 'Все виды',
	filterProperty: 'Фильтр по свойству',
	allProperties: 'Все свойства',
	showing: 'Показано {n} из {total}',
	kindBase: 'базовая',
	kindDerived: 'производная',
	kindSpecial: 'специальная',
	kindArbitrary: 'условная',
	unitsTableLabel: 'Атомы единиц UCUM',
	colCode: 'Код',
	colName: 'Название',
	colProperty: 'Свойство',
	colKind: 'Вид',
	colMetric: 'Метрическая',
	colDefinition: 'Определение',
	colCanonicalShort: 'Каноническая',
	yes: 'да',
	no: 'нет',
	noMatch: 'Нет подходящих единиц. Попробуйте название вроде «liter» или свойство вроде «mass».',
	prefixesHeading: 'Приставки',
	prefixesIntroHtml:
		'Приставки применяются только к метрическим единицам. Показатель степени относится к обеим: <code>cm3</code> — это 10<sup>−6</sup> м³.',
	prefixesLabel: 'Приставки UCUM',
	colCaseInsensitive: 'Без учёта регистра',
	colSymbol: 'Символ',
	colValue: 'Значение',
	aboutHeading: 'Об этих данных',
	aboutAlertHeading: 'Воспроизведено из таблицы UCUM',
	aboutBodyHtml:
		'Специальные единицы лежат на неотносительных шкалах и не имеют канонического кратного; условные единицы — собственные размерности. Как обрабатывается каждая из них, см. в <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">спецификации</a> крейта.'
};

const RU_BY: Partial<Strings> = {};

const ZH_TW: Partial<Strings> = {
	siteTitle: 'ucum-rust — 適用於 Rust 的 UCUM 計量單位',
	unitsTitle: 'UCUM 單位 — ucum-rust',
	metaHome:
		'ucum-rust：適用於 Rust 的統一計量單位代碼（UCUM）。解析、驗證、正規化與換算單位運算式，包括特殊單位與任意單位。零相依套件。',
	metaUnits: '瀏覽全部 UCUM 單位原子與前綴：代碼、名稱、屬性、定義與正規形式，均由 ucum-rust crate 計算得出。',
	skipToContent: '跳到主要內容',
	brandTagline: '適用於 Rust 的 UCUM',
	siteHeader: '網站頁首',
	siteFooter: '網站頁尾',
	navPrimary: '主要導覽',
	navOverview: '總覽',
	navUnits: '單位',
	navApiDocs: 'API 文件',
	pickerTheme: '色彩主題',
	pickerTextSize: '文字大小',
	pickerShare: '分享此頁',
	pickerLanguage: '語言',
	shareCopyLink: '複製連結',
	shareCopied: '已複製連結',
	shareCopyFailed: '無法複製連結',
	footerLicenseHtml:
		'Crate 與網站均採用 <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> 授權 · 使用 <a href="https://svelte.dev">SvelteKit</a> 與 <a href="https://lilydesignsystem.github.io/">Lily Design System</a> 建置',
	footerData: '單位資料：UCUM 表 {version} 版（修訂日期 {date}），未經修改地轉載。其授權聲明的英文原文如下：',
	footerIndependent:
		'ucum-rust 為獨立實作，與 Regenstrief Institute, Inc. 或 The UCUM Organization 沒有隸屬關係，也未獲得其認可或認證。',
	projectTags: '專案標籤',
	tagLanguage: '語言',
	tagStandard: '標準',
	tagDependencies: '相依套件',
	tagZeroDependencies: '無相依',
	tagLicense: '授權',
	ctaGitHub: '在 GitHub 上檢視',
	ctaUnits: '瀏覽單位',
	ctaDocs: 'API 文件',
	translations: '翻譯版本：',
	featuresHeading: '功能一覽',
	statUnits: '個單位原子',
	statPrefixes: '個前綴',
	statSpecial: '個特殊單位',
	statArbitrary: '個任意單位',
	statDependencies: '個相依套件',
	cardTableHeading: '完整的官方表',
	cardTableHtml:
		'本 crate 逐位元組嵌入官方 <code>ucum-essence.xml</code>（UCUM {version}，修訂日期 {date}），也可以在執行時載入任何其他修訂版。',
	cardConformanceHeading: '通過一致性測試',
	cardConformanceHtml: '它通過 UCUM 功能測試套件的每一個案例：558 個驗證案例，以及顯示名稱、換算、乘法與除法案例。',
	cardSpecialHeading: '特殊單位',
	cardSpecialHtml:
		'非比例刻度上的單位透過各自的函式換算：<code>Cel</code>、<code>[degF]</code>、<code>[pH]</code>、<code>Np</code>、<code>B[SPL]</code> 及其他貝爾單位等。誤用（例如 <code>Cel/s</code>）會得到具型別的錯誤。',
	cardArbitraryHeading: '任意單位',
	cardArbitraryHtml:
		'由測定程序定義的單位（如 <code>[iU]</code> 與 <code>[CFU]</code>）各自構成獨立的量綱，因此 <code>[iU]/L</code> 可以換算為 <code>[iU]/mL</code>，但永遠不能換算為 <code>[CFU]</code>。',
	cardExactHeading: '精確的十進位',
	cardExactHtml:
		'十進位因子精確組合，因此 <code>1 [in_i]</code> 正好等於 <code>2.54 cm</code>，<code>1 [ft_i]</code> 正好等於 <code>12 [in_i]</code>，沒有浮點誤差。',
	cardSafeHeading: '安全的設計',
	cardSafeHtml: '沒有相依套件，沒有 <code>unsafe</code> 程式碼，任何輸入都不會導致 panic。錯誤具有型別，並指出問題所在的位置。',
	quickStartHeading: '快速上手',
	installLabel: '安裝指令',
	installLibrary: '函式庫',
	installCli: 'ucum 命令列工具',
	quickStartLabel: 'Rust 快速上手範例',
	examplesHeading: 'UCUM 如何理解一個運算式',
	examplesIntroHtml:
		'這些欄位是 crate 的 <code>ucum</code> 程式在建置網站時產生的輸出，因此顯示名稱與錯誤訊息為英文。正規形式使用 UCUM 的基本單位，所以質量以公克為單位，莫耳是一個純數（6.02214076 × 10<sup>23</sup>）。',
	examplesLabel: 'UCUM 運算式範例',
	colExpression: '運算式',
	colDisplayName: '顯示名稱',
	colCanonical: '正規形式',
	conversionsHeading: '換算',
	conversionsLabel: '換算範例',
	colFrom: '從',
	colTo: '到',
	colResult: '結果',
	errorsHeading: '錯誤',
	errorsLabel: '無效運算式範例',
	colError: '錯誤',
	cliHeading: '命令列',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> 會安裝 <code>ucum</code>，包含子命令 <code>validate</code>、<code>convert</code>、<code>canonical</code>、<code>commensurable</code>、<code>display</code>、<code>info</code>、<code>search</code>、<code>table</code> 與 <code>license</code>。',
	cliLabel: '命令列範例',
	compareHeading: '其他 UCUM crate',
	compareIntroHtml:
		'crates.io 上的 <code>ucum</code> 名稱屬於一個較早、不完整的實作，因此本 crate 以 <code>ucum-rust</code> 發布，並以 <code>ucum_rust</code> 匯入。',
	compareLabel: 'UCUM crate 比較',
	colCrate: 'Crate',
	colStatus: '狀態（2026 年 12 月）',
	colNotes: '說明',
	status1: '0.1.0，最後發布於 2020 年',
	status2: '0.1.0，2026 年',
	status3: '0.9，2026 年',
	notes1: '不完整：未實作單位表 6–23 與任意單位；CeCILL-B',
	notes2Html: 'MIT；相依 <code>thiserror</code>；建置時用 <code>roxmltree</code> 讀取 XML',
	notes3Html: 'Apache-2.0；適用於 FHIRPath；<code>rust_decimal</code>、命令列、WASM；約十幾個相依套件',
	notes4: 'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only；零相依套件；嵌入未經修改的官方表；通過完整的功能測試套件',
	licenseHeading: '授權',
	licenseAlertHeading: 'UCUM 表有自己的授權條款',
	licenseBodyHtml:
		'本 crate 的程式碼採用 MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only 授權。嵌入的 UCUM 表屬於 UCUM 作品，著作權歸 Regenstrief Institute, Inc. 所有，依據 <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> 未經修改地使用。該授權條款允許再散布，但不允許該表的修改版或衍生版本。本 crate 從不編輯該表，本網站也不編輯：單位瀏覽器依 crate 讀取的原樣顯示該表。',
	unitsHeading: 'UCUM 單位',
	unitsIntroHtml:
		'UCUM {version}（修訂日期 {date}）中的全部單位原子，由 <code>ucum-rust</code> crate 讀取。代碼區分大小寫；在<em>公制</em>單位前加上前綴即可縮放（<code>mg</code>、<code>kPa</code>、<code>uL</code>）。正規欄由 crate 計算：一個該單位等於多少 UCUM 基本單位。名稱與屬性依 UCUM 表原樣以英文顯示。',
	searchLabel: '依代碼、名稱、符號或屬性搜尋單位',
	searchPlaceholder: '搜尋：inch、mm[Hg]、pressure…',
	filterKind: '依類別篩選',
	allKinds: '全部類別',
	filterProperty: '依屬性篩選',
	allProperties: '全部屬性',
	showing: '顯示 {n} / {total}',
	kindBase: '基本',
	kindDerived: '導出',
	kindSpecial: '特殊',
	kindArbitrary: '任意',
	unitsTableLabel: 'UCUM 單位原子',
	colCode: '代碼',
	colName: '名稱',
	colProperty: '屬性',
	colKind: '類別',
	colMetric: '公制',
	colDefinition: '定義',
	colCanonicalShort: '正規形式',
	yes: '是',
	no: '否',
	noMatch: '沒有符合的單位。試試名稱（如 “liter”）或屬性（如 “mass”）。',
	prefixesHeading: '前綴',
	prefixesIntroHtml: '前綴只能用於公制單位。指數同時作用於前綴與單位：<code>cm3</code> 等於 10<sup>−6</sup> m³。',
	prefixesLabel: 'UCUM 前綴',
	colCaseInsensitive: '不區分大小寫',
	colSymbol: '符號',
	colValue: '值',
	aboutHeading: '關於這些資料',
	aboutAlertHeading: '轉載自 UCUM 表',
	aboutBodyHtml:
		'特殊單位位於非比例刻度上，沒有正規倍數；任意單位各自構成獨立的量綱。各自的處理方式見 crate 的<a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">規範</a>（英文）。'
};

const BN: Partial<Strings> = {
	siteTitle: 'ucum-rust — Rust-এর জন্য UCUM পরিমাপ একক',
	unitsTitle: 'UCUM একক — ucum-rust',
	metaHome:
		'ucum-rust: Rust-এর জন্য Unified Code for Units of Measure (UCUM)। বিশেষ ও নির্বিচার একক সহ এককের এক্সপ্রেশন পার্স, যাচাই, ক্যানোনিক্যাল রূপে রূপান্তর ও কনভার্ট করুন। শূন্য নির্ভরতা।',
	metaUnits:
		'UCUM-এর সব একক অ্যাটম ও প্রিফিক্স ঘুরে দেখুন: কোড, নাম, বৈশিষ্ট্য, সংজ্ঞা ও ক্যানোনিক্যাল রূপ, ucum-rust ক্রেট যেভাবে হিসাব করে।',
	skipToContent: 'মূল বিষয়বস্তুতে যান',
	brandTagline: 'Rust-এর জন্য UCUM',
	siteHeader: 'সাইটের হেডার',
	siteFooter: 'সাইটের ফুটার',
	navPrimary: 'প্রধান',
	navOverview: 'সংক্ষিপ্ত বিবরণ',
	navUnits: 'একক',
	navApiDocs: 'API ডকুমেন্টেশন',
	pickerTheme: 'রঙের থিম',
	pickerTextSize: 'লেখার আকার',
	pickerShare: 'এই পাতাটি শেয়ার করুন',
	pickerLanguage: 'ভাষা',
	shareCopyLink: 'লিংক কপি করুন',
	shareCopied: 'লিংক কপি হয়েছে',
	shareCopyFailed: 'লিংক কপি করা যায়নি',
	footerLicenseHtml:
		'ক্রেট ও সাইট লাইসেন্সকৃত <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · তৈরি <a href="https://svelte.dev">SvelteKit</a> ও <a href="https://lilydesignsystem.github.io/">Lily Design System</a> দিয়ে',
	footerData:
		'এককের ডেটা: UCUM টেবিল, সংস্করণ {version} (রিভিশন {date}), অপরিবর্তিত অবস্থায় পুনঃপ্রকাশিত। এর লাইসেন্স বিজ্ঞপ্তি, মূল ইংরেজিতে:',
	footerIndependent:
		'ucum-rust একটি স্বাধীন বাস্তবায়ন। Regenstrief Institute, Inc. বা The UCUM Organization-এর সঙ্গে এর কোনো সংশ্লিষ্টতা নেই, এবং তারা একে অনুমোদন বা সনদ প্রদান করেনি।',

	// Home page
	projectTags: 'প্রকল্পের ট্যাগ',
	tagLanguage: 'ভাষা',
	tagStandard: 'মানদণ্ড',
	tagDependencies: 'নির্ভরতা',
	tagZeroDependencies: 'শূন্য নির্ভরতা',
	tagLicense: 'লাইসেন্স',
	ctaGitHub: 'GitHub-এ দেখুন',
	ctaUnits: 'একক ঘুরে দেখুন',
	ctaDocs: 'API ডকুমেন্টেশন',
	translations: 'অনুবাদ:',
	featuresHeading: 'আপনি যা পাবেন',
	statUnits: 'একক অ্যাটম',
	statPrefixes: 'প্রিফিক্স',
	statSpecial: 'বিশেষ একক',
	statArbitrary: 'নির্বিচার একক',
	statDependencies: 'নির্ভরতা',
	cardTableHeading: 'সম্পূর্ণ, অফিসিয়াল টেবিল',
	cardTableHtml:
		'ক্রেটটি অফিসিয়াল <code>ucum-essence.xml</code> (UCUM {version}, রিভিশন {date}) বাইটে বাইটে হুবহু এমবেড করে, এবং রানটাইমে অন্য যেকোনো রিভিশনও লোড করতে পারে।',
	cardConformanceHeading: 'নিয়মসম্মততা পরীক্ষিত',
	cardConformanceHtml:
		'এটি UCUM ফাংশনাল টেস্ট স্যুটের প্রতিটি কেস পাস করে: ৫৫৮টি যাচাই কেস, সঙ্গে ডিসপ্লে নাম, কনভার্শন, গুণ ও ভাগ।',
	cardSpecialHeading: 'বিশেষ একক',
	cardSpecialHtml:
		'অ-অনুপাত স্কেলের একক নিজ নিজ ফাংশনের মাধ্যমে কনভার্ট হয়: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> ও অন্যান্য বেল, এবং আরও। ভুল ব্যবহার, যেমন <code>Cel/s</code>, একটি টাইপযুক্ত ত্রুটি।',
	cardArbitraryHeading: 'নির্বিচার একক',
	cardArbitraryHtml:
		'<code>[iU]</code> ও <code>[CFU]</code>-এর মতো পদ্ধতি-নির্ধারিত একক আলাদা আলাদা মাত্রা, তাই <code>[iU]/L</code> কনভার্ট হয়ে <code>[iU]/mL</code> হয় কিন্তু কখনোই <code>[CFU]</code>-তে নয়।',
	cardExactHeading: 'নিখুঁত দশমিক',
	cardExactHtml:
		'দশমিক গুণকগুলো সুনির্দিষ্টভাবে যুক্ত হয়, তাই <code>1 [in_i]</code> ঠিক <code>2.54 cm</code> এবং <code>1 [ft_i]</code> ঠিক <code>12 [in_i]</code>, ফ্লোটিং-পয়েন্টের কোনো বিচ্যুতি ছাড়াই।',
	cardSafeHeading: 'নকশাতেই নিরাপদ',
	cardSafeHtml:
		'কোনো নির্ভরতা নেই, কোনো <code>unsafe</code> কোড নেই, এবং কোনো ইনপুটই একে প্যানিক করাতে পারে না। ত্রুটিগুলো টাইপযুক্ত এবং সমস্যার অবস্থান জানায়।',
	quickStartHeading: 'দ্রুত শুরু',
	installLabel: 'ইনস্টল কমান্ড',
	installLibrary: 'লাইব্রেরি',
	installCli: 'ucum কমান্ড-লাইন টুল',
	quickStartLabel: 'Rust দ্রুত শুরুর উদাহরণ',
	examplesHeading: 'একটি এক্সপ্রেশন থেকে UCUM যা বোঝে',
	examplesIntroHtml:
		"এই কলামগুলো ক্রেটের <code>ucum</code> বাইনারির আউটপুট, সাইট তৈরির সময় জেনারেট করা, তাই ডিসপ্লে নাম ও ত্রুটিবার্তা ইংরেজিতে। ক্যানোনিক্যাল রূপে UCUM-এর মৌলিক একক ব্যবহৃত হয়, তাই ভর গ্রামে এবং মোল একটি বিশুদ্ধ সংখ্যা (6.02214076 × 10<sup>23</sup>)।",
	examplesLabel: 'UCUM এক্সপ্রেশনের উদাহরণ',
	colExpression: 'এক্সপ্রেশন',
	colDisplayName: 'ডিসপ্লে নাম',
	colCanonical: 'ক্যানোনিক্যাল রূপ',
	conversionsHeading: 'কনভার্শন',
	conversionsLabel: 'কনভার্শনের উদাহরণ',
	colFrom: 'থেকে',
	colTo: 'এতে',
	colResult: 'ফলাফল',
	errorsHeading: 'ত্রুটি',
	errorsLabel: 'অবৈধ এক্সপ্রেশনের উদাহরণ',
	colError: 'ত্রুটি',
	cliHeading: 'কমান্ড লাইন',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> চালালে <code>ucum</code> ইনস্টল হয়, যার সাবকমান্ড: <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> ও <code>license</code>।',
	cliLabel: 'কমান্ড লাইনের উদাহরণ',
	compareHeading: 'অন্যান্য UCUM ক্রেট',
	compareIntroHtml:
		'crates.io-তে <code>ucum</code> নামটি একটি আগের, আংশিক বাস্তবায়নের, তাই এই ক্রেট <code>ucum-rust</code> নামে প্রকাশিত এবং <code>ucum_rust</code> নামে ইমপোর্ট করা হয়।',
	compareLabel: 'UCUM ক্রেটের তুলনা',
	colCrate: 'ক্রেট',
	colStatus: 'অবস্থা (ডিসেম্বর ২০২৬)',
	colNotes: 'মন্তব্য',
	status1: '0.1.0, সর্বশেষ প্রকাশ ২০২০',
	status2: '0.1.0, ২০২৬',
	status3: '0.9, ২০২৬',
	notes1: 'আংশিক: ইউনিট টেবিল ৬–২৩ ও নির্বিচার একক বাস্তবায়িত নয়; CeCILL-B',
	notes2Html: 'MIT; <code>thiserror</code>-এর ওপর নির্ভরশীল; বিল্ড টাইমে <code>roxmltree</code> দিয়ে XML পড়ে',
	notes3Html:
		'Apache-2.0; FHIRPath-কেন্দ্রিক; <code>rust_decimal</code>, CLI, WASM; প্রায় এক ডজন নির্ভরতা',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; শূন্য নির্ভরতা; অফিসিয়াল টেবিল অপরিবর্তিত অবস্থায় এমবেড করে; সম্পূর্ণ ফাংশনাল টেস্ট স্যুট পাস করে',
	licenseHeading: 'লাইসেন্সিং',
	licenseAlertHeading: 'UCUM টেবিলের নিজস্ব লাইসেন্স আছে',
	licenseBodyHtml:
		'ক্রেটের কোড MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only। এমবেড করা UCUM টেবিল হলো UCUM Work, কপিরাইট Regenstrief Institute, Inc.-এর, যা <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>-এর অধীনে অপরিবর্তিত অবস্থায় ব্যবহৃত; এই লাইসেন্স পুনর্বিতরণের অনুমতি দেয়, কিন্তু টেবিলের পরিবর্তিত বা ব্যুৎপন্ন সংস্করণের অনুমতি দেয় না। ক্রেট কখনো এটি সম্পাদনা করে না, এই সাইটও করে না; সাইটের ইউনিট ব্রাউজার টেবিলটি ঠিক সেভাবেই দেখায়, যেভাবে ক্রেট তা পড়ে।',

	// Units page
	unitsHeading: 'UCUM একক',
	unitsIntroHtml:
		'UCUM {version} (রিভিশন {date})-এর প্রতিটি একক অ্যাটম, <code>ucum-rust</code> ক্রেট যেভাবে পড়ে। কোডে বড় ও ছোট হাতের অক্ষর আলাদা; কোনো <em>মেট্রিক</em> এককের আগে প্রিফিক্স বসিয়ে তাকে স্কেল করুন (<code>mg</code>, <code>kPa</code>, <code>uL</code>)। ক্যানোনিক্যাল কলামটি ক্রেট হিসাব করে: UCUM-এর মৌলিক এককে এর একটি একক সমতুল্য। নাম ও বৈশিষ্ট্য UCUM টেবিলে যেমন আছে তেমনই, ইংরেজিতে দেখানো হয়েছে।',
	searchLabel: 'কোড, নাম, চিহ্ন বা বৈশিষ্ট্য দিয়ে একক খুঁজুন',
	searchPlaceholder: 'খুঁজুন: inch, mm[Hg], pressure…',
	filterKind: 'ধরন অনুযায়ী ফিল্টার',
	allKinds: 'সব ধরন',
	filterProperty: 'বৈশিষ্ট্য অনুযায়ী ফিল্টার',
	allProperties: 'সব বৈশিষ্ট্য',
	showing: '{total}টির মধ্যে {n}টি দেখানো হচ্ছে',
	kindBase: 'মৌলিক',
	kindDerived: 'উদ্ভূত',
	kindSpecial: 'বিশেষ',
	kindArbitrary: 'নির্বিচার',
	unitsTableLabel: 'UCUM একক অ্যাটম',
	colCode: 'কোড',
	colName: 'নাম',
	colProperty: 'বৈশিষ্ট্য',
	colKind: 'ধরন',
	colMetric: 'মেট্রিক',
	colDefinition: 'সংজ্ঞা',
	colCanonicalShort: 'ক্যানোনিক্যাল',
	yes: 'হ্যাঁ',
	no: 'না',
	noMatch: 'কোনো একক মেলেনি। “liter”-এর মতো কোনো নাম বা “mass”-এর মতো কোনো বৈশিষ্ট্য চেষ্টা করুন।',
	prefixesHeading: 'প্রিফিক্স',
	prefixesIntroHtml:
		'প্রিফিক্স শুধু মেট্রিক এককে প্রযোজ্য। সূচক (এক্সপোনেন্ট) দুটোর ওপরই প্রযোজ্য: <code>cm3</code> হলো 10<sup>−6</sup> m³।',
	prefixesLabel: 'UCUM প্রিফিক্স',
	colCaseInsensitive: 'কেস-ইনসেনসিটিভ',
	colSymbol: 'চিহ্ন',
	colValue: 'মান',
	aboutHeading: 'এই ডেটা সম্পর্কে',
	aboutAlertHeading: 'UCUM টেবিল থেকে পুনঃপ্রকাশিত',
	aboutBodyHtml:
		'বিশেষ একক অ-অনুপাত স্কেলের এবং এর কোনো ক্যানোনিক্যাল গুণিতক নেই; নির্বিচার একক নিজেরাই একেকটি মাত্রা। প্রতিটিকে কীভাবে দেখা হয়, তা জানতে ক্রেটের <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> দেখুন।'
};

const ID: Partial<Strings> = {
	siteTitle: 'ucum-rust — satuan ukur UCUM untuk Rust',
	unitsTitle: 'Satuan UCUM — ucum-rust',
	metaHome:
		'ucum-rust: Unified Code for Units of Measure (UCUM) untuk Rust. Mengurai, memvalidasi, mengkanonikalkan, dan mengonversi ekspresi satuan, termasuk satuan khusus dan satuan sembarang. Tanpa dependensi.',
	metaUnits:
		'Telusuri semua atom satuan dan prefiks UCUM: kode, nama, properti, definisi, dan bentuk kanonik, sebagaimana dihitung oleh crate ucum-rust.',
	skipToContent: 'Langsung ke konten',
	brandTagline: 'UCUM untuk Rust',
	siteHeader: 'Header situs',
	siteFooter: 'Footer situs',
	navPrimary: 'Utama',
	navOverview: 'Ikhtisar',
	navUnits: 'Satuan',
	navApiDocs: 'Dokumentasi API',
	pickerTheme: 'Tema warna',
	pickerTextSize: 'Ukuran teks',
	pickerShare: 'Bagikan halaman ini',
	pickerLanguage: 'Bahasa',
	shareCopyLink: 'Salin tautan',
	shareCopied: 'Tautan disalin',
	shareCopyFailed: 'Tautan tidak dapat disalin',
	footerLicenseHtml:
		'Crate dan situs dilisensikan di bawah <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Dibangun dengan <a href="https://svelte.dev">SvelteKit</a> dan <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Data satuan: tabel UCUM, versi {version} (revisi {date}), direproduksi tanpa modifikasi. Pemberitahuan lisensinya, dalam bahasa Inggris aslinya:',
	footerIndependent:
		'ucum-rust adalah implementasi independen. Proyek ini tidak berafiliasi dengan, tidak didukung oleh, dan tidak disertifikasi oleh Regenstrief Institute, Inc. maupun The UCUM Organization.',

	// Home page
	projectTags: 'Tag proyek',
	tagLanguage: 'Bahasa',
	tagStandard: 'Standar',
	tagDependencies: 'Dependensi',
	tagZeroDependencies: 'Tanpa dependensi',
	tagLicense: 'Lisensi',
	ctaGitHub: 'Lihat di GitHub',
	ctaUnits: 'Telusuri satuan',
	ctaDocs: 'Dokumentasi API',
	translations: 'Terjemahan:',
	featuresHeading: 'Yang Anda dapatkan',
	statUnits: 'atom satuan',
	statPrefixes: 'prefiks',
	statSpecial: 'satuan khusus',
	statArbitrary: 'satuan sembarang',
	statDependencies: 'dependensi',
	cardTableHeading: 'Tabel resmi yang lengkap',
	cardTableHtml:
		'Crate ini menyematkan <code>ucum-essence.xml</code> resmi (UCUM {version}, revisi {date}) byte demi byte, dan dapat memuat revisi lain mana pun saat runtime.',
	cardConformanceHeading: 'Teruji kesesuaiannya',
	cardConformanceHtml:
		'Lulus setiap kasus dalam rangkaian uji fungsional UCUM: 558 kasus validasi, ditambah nama tampilan, konversi, perkalian, dan pembagian.',
	cardSpecialHeading: 'Satuan khusus',
	cardSpecialHtml:
		'Satuan pada skala nonrasio dikonversi melalui fungsinya: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> dan bel lainnya, dan banyak lagi. Penggunaan yang salah, seperti <code>Cel/s</code>, menghasilkan galat bertipe.',
	cardArbitraryHeading: 'Satuan sembarang',
	cardArbitraryHtml:
		'Satuan yang ditentukan oleh prosedur, seperti <code>[iU]</code> dan <code>[CFU]</code>, merupakan dimensi yang terpisah, sehingga <code>[iU]/L</code> dapat dikonversi ke <code>[iU]/mL</code> tetapi tidak pernah ke <code>[CFU]</code>.',
	cardExactHeading: 'Desimal tepat',
	cardExactHtml:
		'Faktor desimal digabungkan secara tepat, sehingga <code>1 [in_i]</code> tepat <code>2.54 cm</code> dan <code>1 [ft_i]</code> tepat <code>12 [in_i]</code>, tanpa penyimpangan floating-point.',
	cardSafeHeading: 'Aman sejak dirancang',
	cardSafeHtml:
		'Tanpa dependensi dan tanpa kode <code>unsafe</code>, dan tidak ada masukan yang dapat membuatnya mengalami panic. Galat bertipe dan menyertakan posisi masalah.',
	quickStartHeading: 'Mulai cepat',
	installLabel: 'Perintah pemasangan',
	installLibrary: 'pustaka',
	installCli: 'alat baris perintah ucum',
	quickStartLabel: 'Contoh mulai cepat Rust',
	examplesHeading: 'Bagaimana UCUM memahami suatu ekspresi',
	examplesIntroHtml:
		"Kolom-kolom ini adalah keluaran biner <code>ucum</code> milik crate, dihasilkan saat situs dibangun, sehingga nama tampilan dan pesan galat berbahasa Inggris. Bentuk kanonik menggunakan satuan dasar UCUM, sehingga massa dinyatakan dalam gram dan mol adalah bilangan murni (6,02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Contoh ekspresi UCUM',
	colExpression: 'Ekspresi',
	colDisplayName: 'Nama tampilan',
	colCanonical: 'Bentuk kanonik',
	conversionsHeading: 'Konversi',
	conversionsLabel: 'Contoh konversi',
	colFrom: 'Dari',
	colTo: 'Ke',
	colResult: 'Hasil',
	errorsHeading: 'Galat',
	errorsLabel: 'Contoh ekspresi yang tidak valid',
	colError: 'Galat',
	cliHeading: 'Baris perintah',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> memasang <code>ucum</code>, dengan subperintah <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code>, dan <code>license</code>.',
	cliLabel: 'Contoh baris perintah',
	compareHeading: 'Crate UCUM lainnya',
	compareIntroHtml:
		'Nama <code>ucum</code> di crates.io dimiliki oleh implementasi parsial yang lebih lama, sehingga crate ini dipublikasikan sebagai <code>ucum-rust</code> dan diimpor sebagai <code>ucum_rust</code>.',
	compareLabel: 'Perbandingan crate UCUM',
	colCrate: 'Crate',
	colStatus: 'Status (Des 2026)',
	colNotes: 'Catatan',
	status1: '0.1.0, rilis terakhir 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Parsial: tabel satuan 6–23 dan satuan sembarang belum diimplementasikan; CeCILL-B',
	notes2Html: 'MIT; bergantung pada <code>thiserror</code>; membaca XML dengan <code>roxmltree</code> saat build',
	notes3Html:
		'Apache-2.0; berorientasi FHIRPath; <code>rust_decimal</code>, CLI, WASM; sekitar selusin dependensi',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; tanpa dependensi; menyematkan tabel resmi yang tidak dimodifikasi; lulus seluruh rangkaian uji fungsional',
	licenseHeading: 'Lisensi',
	licenseAlertHeading: 'Tabel UCUM memiliki lisensinya sendiri',
	licenseBodyHtml:
		'Kode crate ini berlisensi MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Tabel UCUM yang disematkan adalah UCUM Work, hak cipta Regenstrief Institute, Inc., digunakan tanpa modifikasi berdasarkan <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, yang mengizinkan redistribusi tetapi tidak mengizinkan versi tabel yang dimodifikasi atau turunan. Crate ini tidak pernah mengubahnya, begitu pula situs ini, yang penelusur satuannya menampilkan tabel sebagaimana dibaca oleh crate.',

	// Units page
	unitsHeading: 'Satuan UCUM',
	unitsIntroHtml:
		'Setiap atom satuan dalam UCUM {version} (revisi {date}), sebagaimana dibaca oleh crate <code>ucum-rust</code>. Kode peka huruf besar/kecil; beri prefiks pada satuan <em>metrik</em> untuk menskalakannya (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Kolom kanonik dihitung oleh crate: satu dari satuan tersebut, dalam satuan dasar UCUM. Nama dan properti ditampilkan sebagaimana tercantum dalam tabel UCUM, dalam bahasa Inggris.',
	searchLabel: 'Cari satuan berdasarkan kode, nama, simbol, atau properti',
	searchPlaceholder: 'Cari: inch, mm[Hg], pressure…',
	filterKind: 'Saring menurut jenis',
	allKinds: 'Semua jenis',
	filterProperty: 'Saring menurut properti',
	allProperties: 'Semua properti',
	showing: 'Menampilkan {n} dari {total}',
	kindBase: 'dasar',
	kindDerived: 'turunan',
	kindSpecial: 'khusus',
	kindArbitrary: 'sembarang',
	unitsTableLabel: 'Atom satuan UCUM',
	colCode: 'Kode',
	colName: 'Nama',
	colProperty: 'Properti',
	colKind: 'Jenis',
	colMetric: 'Metrik',
	colDefinition: 'Definisi',
	colCanonicalShort: 'Kanonik',
	yes: 'ya',
	no: 'tidak',
	noMatch: 'Tidak ada satuan yang cocok. Coba nama seperti “liter” atau properti seperti “mass”.',
	prefixesHeading: 'Prefiks',
	prefixesIntroHtml:
		'Prefiks hanya berlaku untuk satuan metrik. Eksponen berlaku untuk keduanya: <code>cm3</code> adalah 10<sup>−6</sup> m³.',
	prefixesLabel: 'Prefiks UCUM',
	colCaseInsensitive: 'Tidak peka huruf',
	colSymbol: 'Simbol',
	colValue: 'Nilai',
	aboutHeading: 'Tentang data ini',
	aboutAlertHeading: 'Direproduksi dari tabel UCUM',
	aboutBodyHtml:
		'Satuan khusus berada pada skala nonrasio dan tidak memiliki kelipatan kanonik; satuan sembarang adalah dimensi tersendiri. Lihat <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spesifikasi</a> crate untuk cara masing-masing diperlakukan.'
};

const JA: Partial<Strings> = {
	siteTitle: 'ucum-rust — Rust 向け UCUM 計量単位',
	unitsTitle: 'UCUM 単位 — ucum-rust',
	metaHome:
		'ucum-rust: Rust 向けの Unified Code for Units of Measure(UCUM)。特殊単位や任意単位を含む単位式の構文解析、検証、正準化、変換ができます。依存クレートはゼロです。',
	metaUnits:
		'UCUM のすべての単位アトムと接頭辞を閲覧できます。コード、名前、性質、定義、正準形は ucum-rust クレートが算出したものです。',
	skipToContent: '本文へスキップ',
	brandTagline: 'Rust 向け UCUM',
	siteHeader: 'サイトヘッダー',
	siteFooter: 'サイトフッター',
	navPrimary: 'メイン',
	navOverview: '概要',
	navUnits: '単位',
	navApiDocs: 'API ドキュメント',
	pickerTheme: 'カラーテーマ',
	pickerTextSize: '文字サイズ',
	pickerShare: 'このページを共有',
	pickerLanguage: '言語',
	shareCopyLink: 'リンクをコピー',
	shareCopied: 'リンクをコピーしました',
	shareCopyFailed: 'リンクをコピーできませんでした',
	footerLicenseHtml:
		'クレートとサイトのライセンス: <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · <a href="https://svelte.dev">SvelteKit</a> と <a href="https://lilydesignsystem.github.io/">Lily Design System</a> で構築',
	footerData:
		'単位データ: UCUM 表 バージョン {version}(改訂日 {date})を無修正で掲載しています。そのライセンス通知を、英語の原文のまま示します。',
	footerIndependent:
		'ucum-rust は独立した実装です。Regenstrief Institute, Inc. および The UCUM Organization とは提携しておらず、承認も認証も受けていません。',

	// Home page
	projectTags: 'プロジェクトのタグ',
	tagLanguage: '言語',
	tagStandard: '規格',
	tagDependencies: '依存関係',
	tagZeroDependencies: '依存ゼロ',
	tagLicense: 'ライセンス',
	ctaGitHub: 'GitHub で見る',
	ctaUnits: '単位を見る',
	ctaDocs: 'API ドキュメント',
	translations: '翻訳:',
	featuresHeading: '主な特長',
	statUnits: '単位アトム',
	statPrefixes: '接頭辞',
	statSpecial: '特殊単位',
	statArbitrary: '任意単位',
	statDependencies: '依存クレート',
	cardTableHeading: '完全な公式表',
	cardTableHtml:
		'このクレートは公式の <code>ucum-essence.xml</code>(UCUM {version}、改訂日 {date})をバイト単位でそのまま埋め込んでおり、ほかの改訂版も実行時に読み込めます。',
	cardConformanceHeading: '適合性テスト済み',
	cardConformanceHtml:
		'UCUM 機能テストスイートの全ケースに合格します。558 件の検証ケースに加え、表示名、変換、乗算、除算のケースも通ります。',
	cardSpecialHeading: '特殊単位',
	cardSpecialHtml:
		'非比例尺度の単位は、それぞれの関数を通して変換されます。<code>Cel</code>、<code>[degF]</code>、<code>[pH]</code>、<code>Np</code>、<code>B[SPL]</code> などのベル系単位が該当します。<code>Cel/s</code> のような誤った使い方は、型付きのエラーになります。',
	cardArbitraryHeading: '任意単位',
	cardArbitraryHtml:
		'<code>[iU]</code> や <code>[CFU]</code> のように手順で定義される単位は、それぞれ独立した次元です。そのため <code>[iU]/L</code> は <code>[iU]/mL</code> に変換できますが、<code>[CFU]</code> には変換できません。',
	cardExactHeading: '厳密な 10 進数',
	cardExactHtml:
		'10 進数の係数を厳密に組み合わせるため、<code>1 [in_i]</code> はちょうど <code>2.54 cm</code>、<code>1 [ft_i]</code> はちょうど <code>12 [in_i]</code> になり、浮動小数点の誤差は生じません。',
	cardSafeHeading: '設計段階からの安全性',
	cardSafeHtml:
		'依存クレートも <code>unsafe</code> コードもなく、どんな入力でもパニックしません。エラーは型付きで、問題の位置も示されます。',
	quickStartHeading: 'クイックスタート',
	installLabel: 'インストールコマンド',
	installLibrary: 'ライブラリ',
	installCli: 'ucum コマンドラインツール',
	quickStartLabel: 'Rust クイックスタートの例',
	examplesHeading: 'UCUM が式をどう解釈するか',
	examplesIntroHtml:
		'これらの列は、サイトのビルド時に生成された、クレートの <code>ucum</code> バイナリの出力です。そのため、表示名とエラーメッセージは英語です。正準形は UCUM の基本単位で表すので、質量はグラム単位となり、モルは純粋な数(6.02214076 × 10<sup>23</sup>)になります。',
	examplesLabel: 'UCUM 式の例',
	colExpression: '式',
	colDisplayName: '表示名',
	colCanonical: '正準形',
	conversionsHeading: '変換',
	conversionsLabel: '変換の例',
	colFrom: '変換元',
	colTo: '変換先',
	colResult: '結果',
	errorsHeading: 'エラー',
	errorsLabel: '無効な式の例',
	colError: 'エラー',
	cliHeading: 'コマンドライン',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> で <code>ucum</code> がインストールされます。サブコマンドは <code>validate</code>、<code>convert</code>、<code>canonical</code>、<code>commensurable</code>、<code>display</code>、<code>info</code>、<code>search</code>、<code>table</code>、<code>license</code> です。',
	cliLabel: 'コマンドラインの例',
	compareHeading: '他の UCUM クレート',
	compareIntroHtml:
		'crates.io の <code>ucum</code> という名前は、以前に公開された一部のみの実装が使っています。そのため、このクレートは <code>ucum-rust</code> として公開し、<code>ucum_rust</code> としてインポートします。',
	compareLabel: 'UCUM クレートの比較',
	colCrate: 'クレート',
	colStatus: '状況(2026年12月)',
	colNotes: '備考',
	status1: '0.1.0、最終リリースは 2020 年',
	status2: '0.1.0、2026 年',
	status3: '0.9、2026 年',
	notes1: '一部のみ: 単位表 6–23 と任意単位は未実装。CeCILL-B',
	notes2Html: 'MIT。<code>thiserror</code> に依存。ビルド時に <code>roxmltree</code> で XML を読み込む',
	notes3Html:
		'Apache-2.0。FHIRPath 指向。<code>rust_decimal</code>、CLI、WASM。依存クレートは十数個',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only。依存ゼロ。公式の表を無修正で埋め込み。機能テストスイートに全件合格',
	licenseHeading: 'ライセンス',
	licenseAlertHeading: 'UCUM 表には独自のライセンスがあります',
	licenseBodyHtml:
		'このクレートのコードのライセンスは MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only です。埋め込まれている UCUM 表は UCUM Work(著作権は Regenstrief Institute, Inc.)であり、<a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> に基づき無修正で使用しています。このライセンスは再配布を認めていますが、表の改変版や派生版は認めていません。クレートは表を一切編集せず、このサイトの単位ブラウザーも、クレートが読み込んだとおりに表を表示します。',

	// Units page
	unitsHeading: 'UCUM 単位',
	unitsIntroHtml:
		'UCUM {version}(改訂日 {date})のすべての単位アトムを、<code>ucum-rust</code> クレートが読み込んだとおりに掲載しています。コードは大文字と小文字を区別します。<em>メートル法</em>の単位には接頭辞を付けて拡大縮小できます(<code>mg</code>、<code>kPa</code>、<code>uL</code>)。正準形の列はクレートが算出したもので、1 単位あたりの値を UCUM の基本単位で表しています。名前と性質は、UCUM 表にあるとおり英語で表示します。',
	searchLabel: 'コード、名前、記号、性質で単位を検索',
	searchPlaceholder: '検索: inch、mm[Hg]、pressure…',
	filterKind: '種類で絞り込み',
	allKinds: 'すべての種類',
	filterProperty: '性質で絞り込み',
	allProperties: 'すべての性質',
	showing: '{total} 件中 {n} 件を表示',
	kindBase: '基本',
	kindDerived: '組立',
	kindSpecial: '特殊',
	kindArbitrary: '任意',
	unitsTableLabel: 'UCUM 単位アトム',
	colCode: 'コード',
	colName: '名前',
	colProperty: '性質',
	colKind: '種類',
	colMetric: 'メートル法',
	colDefinition: '定義',
	colCanonicalShort: '正準形',
	yes: 'はい',
	no: 'いいえ',
	noMatch: '一致する単位がありません。「liter」のような名前や、「mass」のような性質を試してください。',
	prefixesHeading: '接頭辞',
	prefixesIntroHtml:
		'接頭辞はメートル法の単位にのみ付けられます。指数は接頭辞と単位の両方に作用します。<code>cm3</code> は 10<sup>−6</sup> m³ です。',
	prefixesLabel: 'UCUM 接頭辞',
	colCaseInsensitive: '大文字小文字を区別しない',
	colSymbol: '記号',
	colValue: '値',
	aboutHeading: 'このデータについて',
	aboutAlertHeading: 'UCUM 表からそのまま掲載',
	aboutBodyHtml:
		'特殊単位は非比例尺度の単位で、正準な倍数を持ちません。任意単位はそれぞれが独立した次元です。それぞれの扱いは、クレートの <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> を参照してください。'
};

const KO: Partial<Strings> = {
	siteTitle: 'ucum-rust — Rust용 UCUM 측정 단위',
	unitsTitle: 'UCUM 단위 — ucum-rust',
	metaHome:
		'ucum-rust: Rust용 Unified Code for Units of Measure(UCUM). 특수 단위와 임의 단위를 포함해 단위 표현식을 파싱, 검증, 정규화, 변환합니다. 의존성 없음.',
	metaUnits:
		'UCUM 단위 원자와 접두사 전체를 둘러보세요. 코드, 이름, 속성, 정의, 정규 형식은 ucum-rust 크레이트가 계산한 결과입니다.',
	skipToContent: '본문으로 건너뛰기',
	brandTagline: 'Rust용 UCUM',
	siteHeader: '사이트 머리글',
	siteFooter: '사이트 바닥글',
	navPrimary: '주 메뉴',
	navOverview: '개요',
	navUnits: '단위',
	navApiDocs: 'API 문서',
	pickerTheme: '색상 테마',
	pickerTextSize: '글자 크기',
	pickerShare: '이 페이지 공유',
	pickerLanguage: '언어',
	shareCopyLink: '링크 복사',
	shareCopied: '링크를 복사했습니다',
	shareCopyFailed: '링크를 복사하지 못했습니다',
	footerLicenseHtml:
		'크레이트와 사이트는 <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> 라이선스입니다 · <a href="https://svelte.dev">SvelteKit</a>과 <a href="https://lilydesignsystem.github.io/">Lily Design System</a>으로 제작',
	footerData:
		'단위 데이터: UCUM 표 버전 {version}(개정일 {date}), 수정 없이 그대로 수록했습니다. 라이선스 고지는 영어 원문 그대로 다음과 같습니다.',
	footerIndependent:
		'ucum-rust는 독립적인 구현입니다. Regenstrief Institute, Inc. 또는 The UCUM Organization과 제휴 관계가 아니며, 이들의 보증이나 인증을 받지 않았습니다.',

	// Home page
	projectTags: '프로젝트 태그',
	tagLanguage: '언어',
	tagStandard: '표준',
	tagDependencies: '의존성',
	tagZeroDependencies: '의존성 없음',
	tagLicense: '라이선스',
	ctaGitHub: 'GitHub에서 보기',
	ctaUnits: '단위 둘러보기',
	ctaDocs: 'API 문서',
	translations: '번역:',
	featuresHeading: '제공하는 기능',
	statUnits: '단위 원자',
	statPrefixes: '접두사',
	statSpecial: '특수 단위',
	statArbitrary: '임의 단위',
	statDependencies: '의존성',
	cardTableHeading: '완전한 공식 표',
	cardTableHtml:
		'이 크레이트는 공식 <code>ucum-essence.xml</code>(UCUM {version}, 개정일 {date})을 바이트 단위까지 그대로 내장하며, 다른 개정판도 실행 중에 불러올 수 있습니다.',
	cardConformanceHeading: '적합성 테스트 통과',
	cardConformanceHtml:
		'UCUM 기능 테스트 스위트의 모든 케이스를 통과합니다. 검증 케이스 558개와 표시 이름, 변환, 곱셈, 나눗셈 케이스입니다.',
	cardSpecialHeading: '특수 단위',
	cardSpecialHtml:
		'비비례 척도의 단위는 각자의 함수를 거쳐 변환됩니다. <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code>과 그 밖의 벨 단위 등이 해당합니다. <code>Cel/s</code>처럼 잘못 사용하면 타입이 있는 오류가 됩니다.',
	cardArbitraryHeading: '임의 단위',
	cardArbitraryHtml:
		'<code>[iU]</code>, <code>[CFU]</code>처럼 절차로 정의되는 단위는 서로 별개의 차원입니다. 따라서 <code>[iU]/L</code>은 <code>[iU]/mL</code>로 변환되지만 <code>[CFU]</code>로는 절대 변환되지 않습니다.',
	cardExactHeading: '정확한 십진수',
	cardExactHtml:
		'십진 계수를 정확하게 결합하므로 <code>1 [in_i]</code>는 정확히 <code>2.54 cm</code>이고 <code>1 [ft_i]</code>는 정확히 <code>12 [in_i]</code>입니다. 부동소수점 오차가 없습니다.',
	cardSafeHeading: '구조적으로 안전',
	cardSafeHtml:
		'의존성도 <code>unsafe</code> 코드도 없고, 어떤 입력으로도 패닉을 일으킬 수 없습니다. 오류에는 타입이 있으며 문제의 위치를 알려 줍니다.',
	quickStartHeading: '빠른 시작',
	installLabel: '설치 명령',
	installLibrary: '라이브러리',
	installCli: 'ucum 명령줄 도구',
	quickStartLabel: 'Rust 빠른 시작 예제',
	examplesHeading: 'UCUM이 표현식을 해석하는 방식',
	examplesIntroHtml:
		"이 열들은 크레이트의 <code>ucum</code> 바이너리 출력이며 사이트를 빌드할 때 생성되므로 표시 이름과 오류 메시지는 영어입니다. 정규 형식은 UCUM의 기본 단위를 사용하므로 질량은 그램으로, 몰은 순수한 수(6.02214076 × 10<sup>23</sup>)로 표시됩니다.",
	examplesLabel: 'UCUM 표현식 예제',
	colExpression: '표현식',
	colDisplayName: '표시 이름',
	colCanonical: '정규 형식',
	conversionsHeading: '변환',
	conversionsLabel: '변환 예제',
	colFrom: '변환 전',
	colTo: '변환 후',
	colResult: '결과',
	errorsHeading: '오류',
	errorsLabel: '잘못된 표현식 예제',
	colError: '오류',
	cliHeading: '명령줄',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code>를 실행하면 <code>ucum</code>이 설치되며, 하위 명령으로 <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code>, <code>license</code>가 있습니다.',
	cliLabel: '명령줄 예제',
	compareHeading: '다른 UCUM 크레이트',
	compareIntroHtml:
		'crates.io의 <code>ucum</code> 이름은 앞서 나온 부분 구현이 차지하고 있어서, 이 크레이트는 <code>ucum-rust</code>로 게시되고 <code>ucum_rust</code>로 가져옵니다.',
	compareLabel: 'UCUM 크레이트 비교',
	colCrate: '크레이트',
	colStatus: '상태 (2026년 12월)',
	colNotes: '비고',
	status1: '0.1.0, 2020년 마지막 릴리스',
	status2: '0.1.0, 2026년',
	status3: '0.9, 2026년',
	notes1: '부분 구현: 단위 표 6–23과 임의 단위 미구현; CeCILL-B',
	notes2Html: 'MIT; <code>thiserror</code>에 의존; 빌드 시 <code>roxmltree</code>로 XML을 읽음',
	notes3Html:
		'Apache-2.0; FHIRPath 지향; <code>rust_decimal</code>, CLI, WASM; 의존성 약 12개',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; 의존성 없음; 수정되지 않은 공식 표를 내장; 기능 테스트 스위트 전체 통과',
	licenseHeading: '라이선스',
	licenseAlertHeading: 'UCUM 표에는 별도의 라이선스가 있습니다',
	licenseBodyHtml:
		'이 크레이트의 코드는 MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only입니다. 내장된 UCUM 표는 Regenstrief Institute, Inc.가 저작권을 가진 UCUM Work이며, 재배포는 허용하지만 표의 수정본이나 파생본은 허용하지 않는 <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>에 따라 수정 없이 사용합니다. 크레이트는 표를 절대 편집하지 않으며, 이 사이트의 단위 탐색기도 크레이트가 읽은 그대로 표를 보여 줄 뿐입니다.',

	// Units page
	unitsHeading: 'UCUM 단위',
	unitsIntroHtml:
		'UCUM {version}(개정일 {date})의 모든 단위 원자를 <code>ucum-rust</code> 크레이트가 읽은 그대로 보여 줍니다. 코드는 대소문자를 구분합니다. <em>미터법</em> 단위 앞에 접두사를 붙이면 크기가 조정됩니다(<code>mg</code>, <code>kPa</code>, <code>uL</code>). 정규 형식 열은 크레이트가 계산한 값으로, 해당 단위 1을 UCUM의 기본 단위로 나타낸 것입니다. 이름과 속성은 UCUM 표에 나온 그대로 영어로 표시합니다.',
	searchLabel: '코드, 이름, 기호, 속성으로 단위 검색',
	searchPlaceholder: '검색: inch, mm[Hg], pressure…',
	filterKind: '종류로 필터링',
	allKinds: '모든 종류',
	filterProperty: '속성으로 필터링',
	allProperties: '모든 속성',
	showing: '전체 {total}개 중 {n}개 표시',
	kindBase: '기본',
	kindDerived: '유도',
	kindSpecial: '특수',
	kindArbitrary: '임의',
	unitsTableLabel: 'UCUM 단위 원자',
	colCode: '코드',
	colName: '이름',
	colProperty: '속성',
	colKind: '종류',
	colMetric: '미터법',
	colDefinition: '정의',
	colCanonicalShort: '정규 형식',
	yes: '예',
	no: '아니요',
	noMatch: '일치하는 단위가 없습니다. “liter” 같은 이름이나 “mass” 같은 속성으로 검색해 보세요.',
	prefixesHeading: '접두사',
	prefixesIntroHtml:
		'접두사는 미터법 단위에만 적용됩니다. 지수는 접두사와 단위 모두에 적용되므로 <code>cm3</code>는 10<sup>−6</sup> m³입니다.',
	prefixesLabel: 'UCUM 접두사',
	colCaseInsensitive: '대소문자 무시',
	colSymbol: '기호',
	colValue: '값',
	aboutHeading: '이 데이터에 대하여',
	aboutAlertHeading: 'UCUM 표에서 그대로 수록',
	aboutBodyHtml:
		'특수 단위는 비비례 척도에 있어 정규 배수가 없고, 임의 단위는 각각 독립된 차원입니다. 각각이 어떻게 처리되는지는 크레이트의 <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">명세</a>를 참고하세요.'
};

const SW: Partial<Strings> = {
	siteTitle: 'ucum-rust — vipimo vya UCUM kwa Rust',
	unitsTitle: 'Vipimo vya UCUM — ucum-rust',
	metaHome:
		'ucum-rust: Unified Code for Units of Measure (UCUM) kwa Rust. Changanua, thibitisha, rekebisha kuwa umbo la kanuni, na ubadilishe semi za vipimo, ikijumuisha vipimo maalum na holela. Bila tegemezi.',
	metaUnits:
		'Vinjari atomu zote za vipimo na viambishi awali vya UCUM: misimbo, majina, sifa, fasili, na maumbo ya kanuni, kama yanavyokokotolewa na crate ya ucum-rust.',
	skipToContent: 'Ruka hadi maudhui',
	brandTagline: 'UCUM kwa Rust',
	siteHeader: 'Kichwa cha tovuti',
	siteFooter: 'Kijachini cha tovuti',
	navPrimary: 'Kuu',
	navOverview: 'Muhtasari',
	navUnits: 'Vipimo',
	navApiDocs: 'Nyaraka za API',
	pickerTheme: 'Mandhari ya rangi',
	pickerTextSize: 'Ukubwa wa maandishi',
	pickerShare: 'Shiriki ukurasa huu',
	pickerLanguage: 'Lugha',
	shareCopyLink: 'Nakili kiungo',
	shareCopied: 'Kiungo kimenakiliwa',
	shareCopyFailed: 'Imeshindwa kunakili kiungo',
	footerLicenseHtml:
		'Crate na tovuti vimepewa leseni <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Imejengwa kwa <a href="https://svelte.dev">SvelteKit</a> na <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Data ya vipimo: jedwali la UCUM, toleo {version} (marekebisho {date}), limeonyeshwa bila kubadilishwa. Notisi yake ya leseni, kwa Kiingereza asilia:',
	footerIndependent:
		'ucum-rust ni utekelezaji huru. Haihusiani na, haijaidhinishwa wala kuthibitishwa na Regenstrief Institute, Inc. au The UCUM Organization.',

	// Home page
	projectTags: 'Lebo za mradi',
	tagLanguage: 'Lugha',
	tagStandard: 'Kiwango',
	tagDependencies: 'Tegemezi',
	tagZeroDependencies: 'Bila tegemezi',
	tagLicense: 'Leseni',
	ctaGitHub: 'Tazama kwenye GitHub',
	ctaUnits: 'Vinjari vipimo',
	ctaDocs: 'Nyaraka za API',
	translations: 'Tafsiri:',
	featuresHeading: 'Unachopata',
	statUnits: 'atomu za vipimo',
	statPrefixes: 'viambishi awali',
	statSpecial: 'vipimo maalum',
	statArbitrary: 'vipimo holela',
	statDependencies: 'tegemezi',
	cardTableHeading: 'Jedwali kamili na rasmi',
	cardTableHtml:
		'Crate hupachika <code>ucum-essence.xml</code> rasmi (UCUM {version}, marekebisho {date}) baiti kwa baiti, na inaweza kupakia marekebisho mengine yoyote wakati wa utekelezaji.',
	cardConformanceHeading: 'Imejaribiwa kwa kufuata viwango',
	cardConformanceHtml:
		'Inapita kila kisa cha seti ya majaribio ya kiutendaji ya UCUM: visa 558 vya uthibitishaji, pamoja na majina ya kuonyesha, ubadilishaji, ukuzaji, na ugawanyaji.',
	cardSpecialHeading: 'Vipimo maalum',
	cardSpecialHtml:
		'Vipimo vya viwango visivyo vya uwiano hubadilishwa kupitia kazi zake: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> na beli nyingine, na zaidi. Matumizi mabaya, kama <code>Cel/s</code>, ni kosa lenye aina.',
	cardArbitraryHeading: 'Vipimo holela',
	cardArbitraryHtml:
		'Vipimo vilivyofafanuliwa kwa utaratibu kama <code>[iU]</code> na <code>[CFU]</code> ni vipimo tofauti, kwa hiyo <code>[iU]/L</code> hubadilishwa kuwa <code>[iU]/mL</code> lakini kamwe si kuwa <code>[CFU]</code>.',
	cardExactHeading: 'Desimali sahihi',
	cardExactHtml:
		'Vipengele vya desimali huunganishwa kwa usahihi kamili, kwa hiyo <code>1 [in_i]</code> ni hasa <code>2.54 cm</code> na <code>1 [ft_i]</code> ni hasa <code>12 [in_i]</code>, bila mkengeuko wa nukta kuelea.',
	cardSafeHeading: 'Salama kwa muundo',
	cardSafeHtml:
		'Hakuna tegemezi wala msimbo wa <code>unsafe</code>, na hakuna pembejeo inayoweza kuifanya ipate panic. Makosa yana aina na yanaonyesha mahali penye tatizo.',
	quickStartHeading: 'Kuanza haraka',
	installLabel: 'Amri za usakinishaji',
	installLibrary: 'maktaba',
	installCli: 'zana ya mstari wa amri ya ucum',
	quickStartLabel: 'Mfano wa kuanza haraka wa Rust',
	examplesHeading: 'UCUM inaelewaje usemi',
	examplesIntroHtml:
		"Safu hizi ni matokeo ya faili tekelezi ya <code>ucum</code> ya crate, yanayozalishwa tovuti inapojengwa, kwa hiyo majina ya kuonyesha na jumbe za makosa ni kwa Kiingereza. Maumbo ya kanuni hutumia vipimo vya msingi vya UCUM, kwa hiyo uzito uko katika gramu na mol ni namba safi (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Mifano ya semi za UCUM',
	colExpression: 'Usemi',
	colDisplayName: 'Jina la kuonyesha',
	colCanonical: 'Umbo la kanuni',
	conversionsHeading: 'Ubadilishaji',
	conversionsLabel: 'Mifano ya ubadilishaji',
	colFrom: 'Kutoka',
	colTo: 'Kwenda',
	colResult: 'Matokeo',
	errorsHeading: 'Makosa',
	errorsLabel: 'Mifano ya semi batili',
	colError: 'Kosa',
	cliHeading: 'Mstari wa amri',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> husakinisha <code>ucum</code>, ikiwa na amri ndogo <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code>, na <code>license</code>.',
	cliLabel: 'Mifano ya mstari wa amri',
	compareHeading: 'Crate nyingine za UCUM',
	compareIntroHtml:
		'Jina <code>ucum</code> kwenye crates.io ni la utekelezaji wa awali usiokamilika, kwa hiyo crate hii inachapishwa kama <code>ucum-rust</code> na kuingizwa kama <code>ucum_rust</code>.',
	compareLabel: 'Ulinganisho wa crate za UCUM',
	colCrate: 'Crate',
	colStatus: 'Hali (Des 2026)',
	colNotes: 'Maelezo',
	status1: '0.1.0, toleo la mwisho 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Haijakamilika: majedwali ya vipimo 6–23 na vipimo holela havijatekelezwa; CeCILL-B',
	notes2Html: 'MIT; inategemea <code>thiserror</code>; inasoma XML kwa <code>roxmltree</code> wakati wa ujenzi',
	notes3Html:
		'Apache-2.0; imelenga FHIRPath; <code>rust_decimal</code>, CLI, WASM; takriban tegemezi kumi na mbili',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; bila tegemezi; hupachika jedwali rasmi lisilobadilishwa; hupita seti kamili ya majaribio ya kiutendaji',
	licenseHeading: 'Leseni',
	licenseAlertHeading: 'Jedwali la UCUM lina leseni yake',
	licenseBodyHtml:
		'Msimbo wa crate uko chini ya MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Jedwali la UCUM lililopachikwa ni UCUM Work, hakimiliki ya Regenstrief Institute, Inc., linalotumika bila kubadilishwa chini ya <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, inayoruhusu kusambaza tena lakini si matoleo yaliyobadilishwa au yanayotokana na jedwali. Crate haulihariri kamwe, wala tovuti hii, ambayo kivinjari chake cha vipimo huonyesha jedwali kama crate inavyolisoma.',

	// Units page
	unitsHeading: 'Vipimo vya UCUM',
	unitsIntroHtml:
		'Kila atomu ya kipimo katika UCUM {version} (marekebisho {date}), kama crate ya <code>ucum-rust</code> inavyozisoma. Misimbo hutofautisha herufi kubwa na ndogo; weka kiambishi awali kwenye kipimo cha <em>metriki</em> ili kukikuza (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Safu ya kanuni inakokotolewa na crate: kipimo kimoja, katika vipimo vya msingi vya UCUM. Majina na sifa huonyeshwa kama jedwali la UCUM linavyozitoa, kwa Kiingereza.',
	searchLabel: 'Tafuta vipimo kwa msimbo, jina, alama, au sifa',
	searchPlaceholder: 'Tafuta: inch, mm[Hg], pressure…',
	filterKind: 'Chuja kwa aina',
	allKinds: 'Aina zote',
	filterProperty: 'Chuja kwa sifa',
	allProperties: 'Sifa zote',
	showing: 'Inaonyesha {n} kati ya {total}',
	kindBase: 'msingi',
	kindDerived: 'vilivyotokana',
	kindSpecial: 'maalum',
	kindArbitrary: 'holela',
	unitsTableLabel: 'Atomu za vipimo vya UCUM',
	colCode: 'Msimbo',
	colName: 'Jina',
	colProperty: 'Sifa',
	colKind: 'Aina',
	colMetric: 'Metriki',
	colDefinition: 'Fasili',
	colCanonicalShort: 'Kanuni',
	yes: 'ndiyo',
	no: 'hapana',
	noMatch: 'Hakuna kipimo kinacholingana. Jaribu jina kama “liter” au sifa kama “mass”.',
	prefixesHeading: 'Viambishi awali',
	prefixesIntroHtml:
		'Viambishi awali hutumika kwa vipimo vya metriki tu. Kipeo hutumika kwa vyote viwili: <code>cm3</code> ni 10<sup>−6</sup> m³.',
	prefixesLabel: 'Viambishi awali vya UCUM',
	colCaseInsensitive: 'Haijali herufi kubwa/ndogo',
	colSymbol: 'Alama',
	colValue: 'Thamani',
	aboutHeading: 'Kuhusu data hii',
	aboutAlertHeading: 'Imenakiliwa kutoka jedwali la UCUM',
	aboutBodyHtml:
		'Vipimo maalum viko katika viwango visivyo vya uwiano na havina kizidisho cha kanuni; vipimo holela ni vipimo vya pekee. Tazama <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> ya crate kuona kila kimoja kinavyoshughulikiwa.'
};

const SV: Partial<Strings> = {
	siteTitle: 'ucum-rust — UCUM-måttenheter för Rust',
	unitsTitle: 'UCUM-enheter — ucum-rust',
	metaHome:
		'ucum-rust: Unified Code for Units of Measure (UCUM) för Rust. Tolka, validera, kanonisera och konvertera enhetsuttryck, inklusive specialenheter och godtyckliga enheter. Noll beroenden.',
	metaUnits:
		'Bläddra bland alla UCUM-enhetsatomer och prefix: koder, namn, egenskaper, definitioner och kanoniska former, beräknade av cratet ucum-rust.',
	skipToContent: 'Hoppa till innehållet',
	brandTagline: 'UCUM för Rust',
	siteHeader: 'Webbplatsens sidhuvud',
	siteFooter: 'Webbplatsens sidfot',
	navPrimary: 'Huvudmeny',
	navOverview: 'Översikt',
	navUnits: 'Enheter',
	navApiDocs: 'API-dokumentation',
	pickerTheme: 'Färgtema',
	pickerTextSize: 'Textstorlek',
	pickerShare: 'Dela den här sidan',
	pickerLanguage: 'Språk',
	shareCopyLink: 'Kopiera länk',
	shareCopied: 'Länken har kopierats',
	shareCopyFailed: 'Det gick inte att kopiera länken',
	footerLicenseHtml:
		'Cratet och webbplatsen är licensierade under <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Byggd med <a href="https://svelte.dev">SvelteKit</a> och <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Enhetsdata: UCUM-tabellen, version {version} (revision {date}), återgiven oförändrad. Dess licensmeddelande, på originalets engelska:',
	footerIndependent:
		'ucum-rust är en oberoende implementation. Den är inte knuten till, godkänd av eller certifierad av Regenstrief Institute, Inc. eller The UCUM Organization.',

	// Home page
	projectTags: 'Projektetiketter',
	tagLanguage: 'Språk',
	tagStandard: 'Standard',
	tagDependencies: 'Beroenden',
	tagZeroDependencies: 'Noll beroenden',
	tagLicense: 'Licens',
	ctaGitHub: 'Visa på GitHub',
	ctaUnits: 'Bläddra bland enheterna',
	ctaDocs: 'API-dokumentation',
	translations: 'Översättningar:',
	featuresHeading: 'Det här får du',
	statUnits: 'enhetsatomer',
	statPrefixes: 'prefix',
	statSpecial: 'specialenheter',
	statArbitrary: 'godtyckliga enheter',
	statDependencies: 'beroenden',
	cardTableHeading: 'Den kompletta, officiella tabellen',
	cardTableHtml:
		'Cratet bäddar in den officiella <code>ucum-essence.xml</code> (UCUM {version}, revision {date}) byte för byte och kan läsa in vilken annan revision som helst vid körning.',
	cardConformanceHeading: 'Testad för överensstämmelse',
	cardConformanceHtml:
		'Det klarar varje fall i UCUM:s funktionella testsvit: 558 valideringsfall, plus visningsnamn, konverteringar, multiplikation och division.',
	cardSpecialHeading: 'Specialenheter',
	cardSpecialHtml:
		'Enheter på skalor utan kvotegenskap konverteras genom sina funktioner: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> och de andra belenheterna, med flera. Felaktig användning, som <code>Cel/s</code>, ger ett typat fel.',
	cardArbitraryHeading: 'Godtyckliga enheter',
	cardArbitraryHtml:
		'Procedurdefinierade enheter som <code>[iU]</code> och <code>[CFU]</code> är separata dimensioner, så <code>[iU]/L</code> konverteras till <code>[iU]/mL</code> men aldrig till <code>[CFU]</code>.',
	cardExactHeading: 'Exakta decimaler',
	cardExactHtml:
		'Decimala faktorer kombineras exakt, så <code>1 [in_i]</code> är exakt <code>2.54 cm</code> och <code>1 [ft_i]</code> är exakt <code>12 [in_i]</code>, utan flyttalsdrift.',
	cardSafeHeading: 'Säkert från grunden',
	cardSafeHtml:
		'Det finns inga beroenden och ingen <code>unsafe</code>-kod, och ingen indata kan få det att få panik (panic). Felen är typade och anger var problemet finns.',
	quickStartHeading: 'Snabbstart',
	installLabel: 'Installationskommandon',
	installLibrary: 'biblioteket',
	installCli: 'kommandoradsverktyget ucum',
	quickStartLabel: 'Snabbstartsexempel i Rust',
	examplesHeading: 'Hur UCUM tolkar ett uttryck',
	examplesIntroHtml:
		'Kolumnerna är utdata från cratets <code>ucum</code>-binär, genererade när webbplatsen byggs, så visningsnamn och felmeddelanden är på engelska. Kanoniska former använder UCUM:s basenheter, så massa anges i gram och mol är ett rent tal (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Exempel på UCUM-uttryck',
	colExpression: 'Uttryck',
	colDisplayName: 'Visningsnamn',
	colCanonical: 'Kanonisk form',
	conversionsHeading: 'Konverteringar',
	conversionsLabel: 'Exempel på konverteringar',
	colFrom: 'Från',
	colTo: 'Till',
	colResult: 'Resultat',
	errorsHeading: 'Fel',
	errorsLabel: 'Exempel på ogiltiga uttryck',
	colError: 'Fel',
	cliHeading: 'Kommandorad',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installerar <code>ucum</code>, med underkommandona <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> och <code>license</code>.',
	cliLabel: 'Exempel på kommandorad',
	compareHeading: 'Andra UCUM-crates',
	compareIntroHtml:
		'Namnet <code>ucum</code> på crates.io tillhör en tidigare, partiell implementation, så det här cratet publiceras som <code>ucum-rust</code> och importeras som <code>ucum_rust</code>.',
	compareLabel: 'Jämförelse av UCUM-crates',
	colCrate: 'Crate',
	colStatus: 'Status (dec 2026)',
	colNotes: 'Anmärkningar',
	status1: '0.1.0, senast utgiven 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Partiell: enhetstabellerna 6–23 och godtyckliga enheter är inte implementerade; CeCILL-B',
	notes2Html: 'MIT; beror på <code>thiserror</code>; läser XML med <code>roxmltree</code> vid byggtid',
	notes3Html:
		'Apache-2.0; FHIRPath-orienterad; <code>rust_decimal</code>, CLI, WASM; ett dussin beroenden',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; noll beroenden; bäddar in den oförändrade officiella tabellen; klarar hela den funktionella testsviten',
	licenseHeading: 'Licensiering',
	licenseAlertHeading: 'UCUM-tabellen har en egen licens',
	licenseBodyHtml:
		'Cratets kod är MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Den inbäddade UCUM-tabellen är UCUM Work, upphovsrätt Regenstrief Institute, Inc., och används oförändrad enligt <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, som tillåter vidaredistribution men inte ändrade eller härledda versioner av tabellen. Cratet redigerar den aldrig, och det gör inte heller den här webbplatsen, vars enhetsbläddrare visar tabellen så som cratet läser den.',

	// Units page
	unitsHeading: 'UCUM-enheter',
	unitsIntroHtml:
		'Varje enhetsatom i UCUM {version} (revision {date}), så som cratet <code>ucum-rust</code> läser dem. Koder är skiftlägeskänsliga; sätt ett prefix framför en <em>metrisk</em> enhet för att skala den (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Kolumnen för kanonisk form beräknas av cratet: en av enheten, uttryckt i UCUM:s basenheter. Namn och egenskaper visas så som UCUM-tabellen anger dem, på engelska.',
	searchLabel: 'Sök enheter efter kod, namn, symbol eller egenskap',
	searchPlaceholder: 'Sök: inch, mm[Hg], pressure…',
	filterKind: 'Filtrera efter typ',
	allKinds: 'Alla typer',
	filterProperty: 'Filtrera efter egenskap',
	allProperties: 'Alla egenskaper',
	showing: 'Visar {n} av {total}',
	kindBase: 'bas',
	kindDerived: 'härledd',
	kindSpecial: 'special',
	kindArbitrary: 'godtycklig',
	unitsTableLabel: 'UCUM-enhetsatomer',
	colCode: 'Kod',
	colName: 'Namn',
	colProperty: 'Egenskap',
	colKind: 'Typ',
	colMetric: 'Metrisk',
	colDefinition: 'Definition',
	colCanonicalShort: 'Kanonisk',
	yes: 'ja',
	no: 'nej',
	noMatch: 'Ingen enhet matchar. Prova ett namn som “liter” eller en egenskap som “mass”.',
	prefixesHeading: 'Prefix',
	prefixesIntroHtml:
		'Prefix gäller bara metriska enheter. Exponenten gäller båda: <code>cm3</code> är 10<sup>−6</sup> m³.',
	prefixesLabel: 'UCUM-prefix',
	colCaseInsensitive: 'Skiftlägesokänslig',
	colSymbol: 'Symbol',
	colValue: 'Värde',
	aboutHeading: 'Om dessa data',
	aboutAlertHeading: 'Återgiven från UCUM-tabellen',
	aboutBodyHtml:
		'Specialenheter ligger på skalor utan kvotegenskap och har ingen kanonisk multipel; godtyckliga enheter är egna dimensioner. Se cratets <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> för hur var och en behandlas.'
};

const NL: Partial<Strings> = {
	siteTitle: 'ucum-rust — UCUM-meeteenheden voor Rust',
	unitsTitle: 'UCUM-eenheden — ucum-rust',
	metaHome:
		'ucum-rust: de Unified Code for Units of Measure (UCUM) voor Rust. Parseer, valideer, canonicaliseer en converteer eenheidsuitdrukkingen, inclusief speciale en arbitraire eenheden. Geen afhankelijkheden.',
	metaUnits:
		'Blader door alle UCUM-eenheidsatomen en voorvoegsels: codes, namen, eigenschappen, definities en canonieke vormen, zoals berekend door de crate ucum-rust.',
	skipToContent: 'Naar de inhoud springen',
	brandTagline: 'UCUM voor Rust',
	siteHeader: 'Sitekop',
	siteFooter: 'Sitevoet',
	navPrimary: 'Hoofdnavigatie',
	navOverview: 'Overzicht',
	navUnits: 'Eenheden',
	navApiDocs: 'API-documentatie',
	pickerTheme: 'Kleurthema',
	pickerTextSize: 'Tekstgrootte',
	pickerShare: 'Deze pagina delen',
	pickerLanguage: 'Taal',
	shareCopyLink: 'Link kopiëren',
	shareCopied: 'Link gekopieerd',
	shareCopyFailed: 'Link kopiëren mislukt',
	footerLicenseHtml:
		'Crate en site gelicentieerd onder <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Gebouwd met <a href="https://svelte.dev">SvelteKit</a> en het <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Eenheidsgegevens: de UCUM-tabel, versie {version} (revisie {date}), ongewijzigd overgenomen. De licentiemelding ervan, in het oorspronkelijke Engels:',
	footerIndependent:
		'ucum-rust is een onafhankelijke implementatie. Het is niet verbonden aan, goedgekeurd door of gecertificeerd door Regenstrief Institute, Inc. of The UCUM Organization.',

	// Home page
	projectTags: 'Projectlabels',
	tagLanguage: 'Taal',
	tagStandard: 'Standaard',
	tagDependencies: 'Afhankelijkheden',
	tagZeroDependencies: 'Geen afhankelijkheden',
	tagLicense: 'Licentie',
	ctaGitHub: 'Bekijken op GitHub',
	ctaUnits: 'Door de eenheden bladeren',
	ctaDocs: 'API-documentatie',
	translations: 'Vertalingen:',
	featuresHeading: 'Wat je krijgt',
	statUnits: 'eenheidsatomen',
	statPrefixes: 'voorvoegsels',
	statSpecial: 'speciale eenheden',
	statArbitrary: 'arbitraire eenheden',
	statDependencies: 'afhankelijkheden',
	cardTableHeading: 'De complete, officiële tabel',
	cardTableHtml:
		'De crate bevat het officiële <code>ucum-essence.xml</code> (UCUM {version}, revisie {date}) byte voor byte en kan tijdens de uitvoering elke andere revisie laden.',
	cardConformanceHeading: 'Getest op conformiteit',
	cardConformanceHtml:
		'Slaagt voor elk geval van de functionele testsuite van UCUM: 558 validatiegevallen, plus weergavenamen, conversies, vermenigvuldiging en deling.',
	cardSpecialHeading: 'Speciale eenheden',
	cardSpecialHtml:
		'Eenheden op niet-ratioschalen worden geconverteerd via hun functies: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> en de andere bels, en meer. Verkeerd gebruik, zoals <code>Cel/s</code>, levert een getypeerde fout op.',
	cardArbitraryHeading: 'Arbitraire eenheden',
	cardArbitraryHtml:
		'Eenheden die door een procedure worden gedefinieerd, zoals <code>[iU]</code> en <code>[CFU]</code>, zijn aparte dimensies: <code>[iU]/L</code> wordt dus geconverteerd naar <code>[iU]/mL</code>, maar nooit naar <code>[CFU]</code>.',
	cardExactHeading: 'Exacte decimalen',
	cardExactHtml:
		'Decimale factoren worden exact gecombineerd, dus <code>1 [in_i]</code> is exact <code>2.54 cm</code> en <code>1 [ft_i]</code> is exact <code>12 [in_i]</code>, zonder afwijkingen door drijvendekommagetallen.',
	cardSafeHeading: 'Veilig door ontwerp',
	cardSafeHtml:
		'Er zijn geen afhankelijkheden en geen <code>unsafe</code>-code, en geen enkele invoer kan een paniek (panic) veroorzaken. Fouten zijn getypeerd en geven de positie van het probleem aan.',
	quickStartHeading: 'Snel aan de slag',
	installLabel: 'Installatieopdrachten',
	installLibrary: 'de bibliotheek',
	installCli: 'het opdrachtregelprogramma ucum',
	quickStartLabel: 'Voorbeeld voor snel aan de slag met Rust',
	examplesHeading: 'Wat UCUM van een uitdrukking maakt',
	examplesIntroHtml:
		"Deze kolommen zijn de uitvoer van het binaire bestand <code>ucum</code> van de crate, gegenereerd bij het bouwen van de site; weergavenamen en foutmeldingen zijn dus in het Engels. Canonieke vormen gebruiken de basiseenheden van UCUM, dus massa is in grammen en de mol is een zuiver getal (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Voorbeelden van UCUM-uitdrukkingen',
	colExpression: 'Uitdrukking',
	colDisplayName: 'Weergavenaam',
	colCanonical: 'Canonieke vorm',
	conversionsHeading: 'Conversies',
	conversionsLabel: 'Voorbeelden van conversies',
	colFrom: 'Van',
	colTo: 'Naar',
	colResult: 'Resultaat',
	errorsHeading: 'Fouten',
	errorsLabel: 'Voorbeelden van ongeldige uitdrukkingen',
	colError: 'Fout',
	cliHeading: 'Opdrachtregel',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installeert <code>ucum</code>, met de subopdrachten <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> en <code>license</code>.',
	cliLabel: 'Voorbeelden van opdrachtregelgebruik',
	compareHeading: 'Andere UCUM-crates',
	compareIntroHtml:
		'De naam <code>ucum</code> op crates.io is in gebruik voor een eerdere, onvolledige implementatie; daarom wordt deze crate gepubliceerd als <code>ucum-rust</code> en geïmporteerd als <code>ucum_rust</code>.',
	compareLabel: 'UCUM-crates vergeleken',
	colCrate: 'Crate',
	colStatus: 'Status (dec. 2026)',
	colNotes: 'Opmerkingen',
	status1: '0.1.0, laatst uitgebracht in 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Gedeeltelijk: eenheidstabellen 6–23 en arbitraire eenheden niet geïmplementeerd; CeCILL-B',
	notes2Html: 'MIT; hangt af van <code>thiserror</code>; leest de XML met <code>roxmltree</code> tijdens het bouwen',
	notes3Html:
		'Apache-2.0; gericht op FHIRPath; <code>rust_decimal</code>, CLI, WASM; ongeveer een dozijn afhankelijkheden',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; geen afhankelijkheden; bevat de ongewijzigde officiële tabel; slaagt voor de volledige functionele testsuite',
	licenseHeading: 'Licentie',
	licenseAlertHeading: 'De UCUM-tabel heeft een eigen licentie',
	licenseBodyHtml:
		'De code van de crate valt onder MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. De ingebedde UCUM-tabel is het UCUM Work, auteursrecht Regenstrief Institute, Inc., ongewijzigd gebruikt onder de <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, die herdistributie toestaat, maar geen gewijzigde of afgeleide versies van de tabel. De crate wijzigt de tabel nooit, en deze site evenmin: de eenhedenbrowser toont de tabel zoals de crate hem leest.',

	// Units page
	unitsHeading: 'UCUM-eenheden',
	unitsIntroHtml:
		'Alle eenheidsatomen in UCUM {version} (revisie {date}), zoals de crate <code>ucum-rust</code> ze leest. Codes zijn hoofdlettergevoelig; zet een voorvoegsel voor een <em>metrische</em> eenheid om die te schalen (<code>mg</code>, <code>kPa</code>, <code>uL</code>). De canonieke kolom wordt door de crate berekend: één van de eenheid, in de basiseenheden van UCUM. Namen en eigenschappen worden getoond zoals de UCUM-tabel ze geeft, in het Engels.',
	searchLabel: 'Eenheden zoeken op code, naam, symbool of eigenschap',
	searchPlaceholder: 'Zoeken: inch, mm[Hg], pressure…',
	filterKind: 'Filteren op soort',
	allKinds: 'Alle soorten',
	filterProperty: 'Filteren op eigenschap',
	allProperties: 'Alle eigenschappen',
	showing: '{n} van {total} weergegeven',
	kindBase: 'basis',
	kindDerived: 'afgeleid',
	kindSpecial: 'speciaal',
	kindArbitrary: 'arbitrair',
	unitsTableLabel: 'UCUM-eenheidsatomen',
	colCode: 'Code',
	colName: 'Naam',
	colProperty: 'Eigenschap',
	colKind: 'Soort',
	colMetric: 'Metrisch',
	colDefinition: 'Definitie',
	colCanonicalShort: 'Canoniek',
	yes: 'ja',
	no: 'nee',
	noMatch: 'Geen eenheid gevonden. Probeer een naam zoals “liter” of een eigenschap zoals “mass”.',
	prefixesHeading: 'Voorvoegsels',
	prefixesIntroHtml:
		'Voorvoegsels gelden alleen voor metrische eenheden. De exponent geldt voor beide: <code>cm3</code> is 10<sup>−6</sup> m³.',
	prefixesLabel: 'UCUM-voorvoegsels',
	colCaseInsensitive: 'Hoofdletterongevoelig',
	colSymbol: 'Symbool',
	colValue: 'Waarde',
	aboutHeading: 'Over deze gegevens',
	aboutAlertHeading: 'Overgenomen uit de UCUM-tabel',
	aboutBodyHtml:
		'Speciale eenheden staan op niet-ratioschalen en hebben geen canoniek veelvoud; arbitraire eenheden zijn dimensies op zich. Zie de <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">specificatie</a> van de crate (in het Engels) voor hoe elk ervan wordt behandeld.'
};

const VI: Partial<Strings> = {
	siteTitle: 'ucum-rust — đơn vị đo lường UCUM cho Rust',
	unitsTitle: 'Đơn vị UCUM — ucum-rust',
	metaHome:
		'ucum-rust: Bộ mã thống nhất cho đơn vị đo lường (UCUM) dành cho Rust. Phân tích cú pháp, xác thực, chuẩn hóa và quy đổi biểu thức đơn vị, kể cả đơn vị đặc biệt và đơn vị tùy ý. Không có phụ thuộc.',
	metaUnits:
		'Duyệt tất cả nguyên tử đơn vị và tiền tố UCUM: mã, tên, thuộc tính, định nghĩa và dạng chuẩn, do crate ucum-rust tính toán.',
	skipToContent: 'Chuyển đến nội dung',
	brandTagline: 'UCUM cho Rust',
	siteHeader: 'Đầu trang',
	siteFooter: 'Chân trang',
	navPrimary: 'Chính',
	navOverview: 'Tổng quan',
	navUnits: 'Đơn vị',
	navApiDocs: 'Tài liệu API',
	pickerTheme: 'Giao diện màu',
	pickerTextSize: 'Cỡ chữ',
	pickerShare: 'Chia sẻ trang này',
	pickerLanguage: 'Ngôn ngữ',
	shareCopyLink: 'Sao chép liên kết',
	shareCopied: 'Đã sao chép liên kết',
	shareCopyFailed: 'Không thể sao chép liên kết',
	footerLicenseHtml:
		'Crate và trang web được cấp phép <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Xây dựng bằng <a href="https://svelte.dev">SvelteKit</a> và <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Dữ liệu đơn vị: bảng UCUM, phiên bản {version} (bản sửa đổi {date}), được tái hiện nguyên vẹn. Thông báo giấy phép của bảng, bằng tiếng Anh gốc:',
	footerIndependent:
		'ucum-rust là một bản triển khai độc lập. Dự án không liên kết với, không được bảo trợ hay chứng nhận bởi Regenstrief Institute, Inc. hay The UCUM Organization.',

	// Home page
	projectTags: 'Thẻ dự án',
	tagLanguage: 'Ngôn ngữ',
	tagStandard: 'Tiêu chuẩn',
	tagDependencies: 'Phụ thuộc',
	tagZeroDependencies: 'Không phụ thuộc',
	tagLicense: 'Giấy phép',
	ctaGitHub: 'Xem trên GitHub',
	ctaUnits: 'Duyệt các đơn vị',
	ctaDocs: 'Tài liệu API',
	translations: 'Bản dịch:',
	featuresHeading: 'Bạn nhận được gì',
	statUnits: 'nguyên tử đơn vị',
	statPrefixes: 'tiền tố',
	statSpecial: 'đơn vị đặc biệt',
	statArbitrary: 'đơn vị tùy ý',
	statDependencies: 'phụ thuộc',
	cardTableHeading: 'Bảng chính thức, đầy đủ',
	cardTableHtml:
		'Crate nhúng sẵn tệp <code>ucum-essence.xml</code> chính thức (UCUM {version}, bản sửa đổi {date}) nguyên từng byte, và có thể nạp bất kỳ bản sửa đổi nào khác khi chạy.',
	cardConformanceHeading: 'Đã kiểm thử tính tuân thủ',
	cardConformanceHtml:
		'Crate vượt qua mọi ca của bộ kiểm thử chức năng UCUM: 558 ca xác thực, cùng với tên hiển thị, quy đổi, phép nhân và phép chia.',
	cardSpecialHeading: 'Đơn vị đặc biệt',
	cardSpecialHtml:
		'Các đơn vị trên thang không theo tỉ lệ được quy đổi thông qua các hàm của chúng: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> cùng các đơn vị bel khác, và nhiều đơn vị nữa. Dùng sai, chẳng hạn <code>Cel/s</code>, sẽ gây ra lỗi có kiểu cụ thể.',
	cardArbitraryHeading: 'Đơn vị tùy ý',
	cardArbitraryHtml:
		'Các đơn vị được định nghĩa theo quy trình như <code>[iU]</code> và <code>[CFU]</code> là những thứ nguyên riêng biệt, nên <code>[iU]/L</code> quy đổi được sang <code>[iU]/mL</code> nhưng không bao giờ sang <code>[CFU]</code>.',
	cardExactHeading: 'Số thập phân chính xác',
	cardExactHtml:
		'Các hệ số thập phân được kết hợp chính xác tuyệt đối, nên <code>1 [in_i]</code> đúng bằng <code>2.54 cm</code> và <code>1 [ft_i]</code> đúng bằng <code>12 [in_i]</code>, không có sai lệch dấu phẩy động.',
	cardSafeHeading: 'An toàn ngay từ thiết kế',
	cardSafeHtml:
		'Không có phụ thuộc, không có mã <code>unsafe</code>, và không đầu vào nào có thể khiến crate panic. Lỗi có kiểu cụ thể và cho biết vị trí của vấn đề.',
	quickStartHeading: 'Bắt đầu nhanh',
	installLabel: 'Lệnh cài đặt',
	installLibrary: 'thư viện',
	installCli: 'công cụ dòng lệnh ucum',
	quickStartLabel: 'Ví dụ bắt đầu nhanh với Rust',
	examplesHeading: 'UCUM hiểu một biểu thức như thế nào',
	examplesIntroHtml:
		'Các cột này là kết quả đầu ra của tệp thực thi <code>ucum</code> trong crate, được tạo khi xây dựng trang web, nên tên hiển thị và thông báo lỗi bằng tiếng Anh. Dạng chuẩn dùng các đơn vị cơ bản của UCUM, nên khối lượng tính bằng gam và mol là một số thuần túy (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Ví dụ biểu thức UCUM',
	colExpression: 'Biểu thức',
	colDisplayName: 'Tên hiển thị',
	colCanonical: 'Dạng chuẩn',
	conversionsHeading: 'Quy đổi',
	conversionsLabel: 'Ví dụ quy đổi',
	colFrom: 'Từ',
	colTo: 'Sang',
	colResult: 'Kết quả',
	errorsHeading: 'Lỗi',
	errorsLabel: 'Ví dụ biểu thức không hợp lệ',
	colError: 'Lỗi',
	cliHeading: 'Dòng lệnh',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> cài đặt <code>ucum</code>, với các lệnh con <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> và <code>license</code>.',
	cliLabel: 'Ví dụ dòng lệnh',
	compareHeading: 'Các crate UCUM khác',
	compareIntroHtml:
		'Tên <code>ucum</code> trên crates.io thuộc về một bản triển khai trước đó, chưa đầy đủ, nên crate này được phát hành với tên <code>ucum-rust</code> và được nhập là <code>ucum_rust</code>.',
	compareLabel: 'So sánh các crate UCUM',
	colCrate: 'Crate',
	colStatus: 'Trạng thái (12/2026)',
	colNotes: 'Ghi chú',
	status1: '0.1.0, phát hành lần cuối năm 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Chưa đầy đủ: chưa triển khai các bảng đơn vị 6–23 và đơn vị tùy ý; CeCILL-B',
	notes2Html: 'MIT; phụ thuộc vào <code>thiserror</code>; đọc XML bằng <code>roxmltree</code> tại thời điểm biên dịch',
	notes3Html:
		'Apache-2.0; hướng tới FHIRPath; <code>rust_decimal</code>, CLI, WASM; khoảng một chục phụ thuộc',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; không có phụ thuộc; nhúng bảng chính thức chưa sửa đổi; vượt qua toàn bộ bộ kiểm thử chức năng',
	licenseHeading: 'Giấy phép',
	licenseAlertHeading: 'Bảng UCUM có giấy phép riêng',
	licenseBodyHtml:
		'Mã nguồn của crate được cấp phép MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Bảng UCUM được nhúng là UCUM Work, bản quyền thuộc Regenstrief Institute, Inc., được dùng nguyên vẹn theo <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, giấy phép cho phép phân phối lại nhưng không cho phép các phiên bản sửa đổi hay phái sinh của bảng. Crate không bao giờ chỉnh sửa bảng này, và trang web này cũng vậy: trình duyệt đơn vị của trang hiển thị bảng đúng như crate đọc nó.',

	// Units page
	unitsHeading: 'Đơn vị UCUM',
	unitsIntroHtml:
		'Mọi nguyên tử đơn vị trong UCUM {version} (bản sửa đổi {date}), đúng như crate <code>ucum-rust</code> đọc được. Mã phân biệt chữ hoa chữ thường; thêm tiền tố vào đơn vị <em>hệ mét</em> để thay đổi tỉ lệ (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Cột dạng chuẩn do crate tính: tức là chính đơn vị đó được quy về các đơn vị cơ bản của UCUM. Tên và thuộc tính được hiển thị đúng như bảng UCUM cung cấp, bằng tiếng Anh.',
	searchLabel: 'Tìm đơn vị theo mã, tên, ký hiệu hoặc thuộc tính',
	searchPlaceholder: 'Tìm kiếm: inch, mm[Hg], pressure…',
	filterKind: 'Lọc theo loại',
	allKinds: 'Tất cả loại',
	filterProperty: 'Lọc theo thuộc tính',
	allProperties: 'Tất cả thuộc tính',
	showing: 'Hiển thị {n} trên {total}',
	kindBase: 'cơ bản',
	kindDerived: 'dẫn xuất',
	kindSpecial: 'đặc biệt',
	kindArbitrary: 'tùy ý',
	unitsTableLabel: 'Các nguyên tử đơn vị UCUM',
	colCode: 'Mã',
	colName: 'Tên',
	colProperty: 'Thuộc tính',
	colKind: 'Loại',
	colMetric: 'Hệ mét',
	colDefinition: 'Định nghĩa',
	colCanonicalShort: 'Dạng chuẩn',
	yes: 'có',
	no: 'không',
	noMatch: 'Không có đơn vị nào khớp. Hãy thử một tên như “liter” hoặc một thuộc tính như “mass”.',
	prefixesHeading: 'Tiền tố',
	prefixesIntroHtml:
		'Tiền tố chỉ áp dụng cho đơn vị hệ mét. Số mũ áp dụng cho cả hai: <code>cm3</code> là 10<sup>−6</sup> m³.',
	prefixesLabel: 'Các tiền tố UCUM',
	colCaseInsensitive: 'Không phân biệt hoa thường',
	colSymbol: 'Ký hiệu',
	colValue: 'Giá trị',
	aboutHeading: 'Về dữ liệu này',
	aboutAlertHeading: 'Được tái hiện từ bảng UCUM',
	aboutBodyHtml:
		'Đơn vị đặc biệt nằm trên thang không theo tỉ lệ và không có bội số chuẩn; đơn vị tùy ý là các thứ nguyên riêng. Xem <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> của crate để biết cách xử lý từng loại.'
};

const DE: Partial<Strings> = {
	siteTitle: 'ucum-rust — UCUM-Maßeinheiten für Rust',
	unitsTitle: 'UCUM-Einheiten — ucum-rust',
	metaHome:
		'ucum-rust: der Unified Code for Units of Measure (UCUM) für Rust. Einheitenausdrücke parsen, validieren, kanonisieren und umrechnen, einschließlich spezieller und arbiträrer Einheiten. Keine Abhängigkeiten.',
	metaUnits:
		'Alle UCUM-Einheitenatome und -Präfixe durchsuchen: Codes, Namen, Eigenschaften, Definitionen und kanonische Formen, berechnet vom Crate ucum-rust.',
	skipToContent: 'Zum Inhalt springen',
	brandTagline: 'UCUM für Rust',
	siteHeader: 'Kopfbereich der Website',
	siteFooter: 'Fußbereich der Website',
	navPrimary: 'Hauptnavigation',
	navOverview: 'Überblick',
	navUnits: 'Einheiten',
	navApiDocs: 'API-Dokumentation',
	pickerTheme: 'Farbschema',
	pickerTextSize: 'Textgröße',
	pickerShare: 'Diese Seite teilen',
	pickerLanguage: 'Sprache',
	shareCopyLink: 'Link kopieren',
	shareCopied: 'Link kopiert',
	shareCopyFailed: 'Link konnte nicht kopiert werden',
	footerLicenseHtml:
		'Crate und Website lizenziert unter <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Erstellt mit <a href="https://svelte.dev">SvelteKit</a> und dem <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Einheitendaten: die UCUM-Tabelle, Version {version} (Revision {date}), unverändert wiedergegeben. Ihr Lizenzhinweis im englischen Original:',
	footerIndependent:
		'ucum-rust ist eine unabhängige Implementierung. Sie steht in keiner Verbindung zu Regenstrief Institute, Inc. oder The UCUM Organization und wird weder von ihnen unterstützt noch zertifiziert.',

	// Home page
	projectTags: 'Projekt-Tags',
	tagLanguage: 'Sprache',
	tagStandard: 'Standard',
	tagDependencies: 'Abhängigkeiten',
	tagZeroDependencies: 'Keine Abhängigkeiten',
	tagLicense: 'Lizenz',
	ctaGitHub: 'Auf GitHub ansehen',
	ctaUnits: 'Einheiten durchsuchen',
	ctaDocs: 'API-Dokumentation',
	translations: 'Übersetzungen:',
	featuresHeading: 'Das bekommen Sie',
	statUnits: 'Einheitenatome',
	statPrefixes: 'Präfixe',
	statSpecial: 'spezielle Einheiten',
	statArbitrary: 'arbiträre Einheiten',
	statDependencies: 'Abhängigkeiten',
	cardTableHeading: 'Die vollständige, offizielle Tabelle',
	cardTableHtml:
		'Das Crate bettet die offizielle <code>ucum-essence.xml</code> (UCUM {version}, Revision {date}) Byte für Byte ein und kann zur Laufzeit jede andere Revision laden.',
	cardConformanceHeading: 'Auf Konformität getestet',
	cardConformanceHtml:
		'Es besteht jeden Fall der funktionalen UCUM-Testsuite: 558 Validierungsfälle sowie Anzeigenamen, Umrechnungen, Multiplikation und Division.',
	cardSpecialHeading: 'Spezielle Einheiten',
	cardSpecialHtml:
		'Einheiten auf Nicht-Verhältnisskalen werden über ihre Funktionen umgerechnet: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> und die übrigen Bel-Einheiten und mehr. Fehlgebrauch, etwa <code>Cel/s</code>, ergibt einen typisierten Fehler.',
	cardArbitraryHeading: 'Arbiträre Einheiten',
	cardArbitraryHtml:
		'Verfahrensdefinierte Einheiten wie <code>[iU]</code> und <code>[CFU]</code> sind getrennte Dimensionen: <code>[iU]/L</code> lässt sich in <code>[iU]/mL</code> umrechnen, aber nie in <code>[CFU]</code>.',
	cardExactHeading: 'Exakte Dezimalzahlen',
	cardExactHtml:
		'Dezimalfaktoren werden exakt verrechnet, sodass <code>1 [in_i]</code> genau <code>2.54 cm</code> und <code>1 [ft_i]</code> genau <code>12 [in_i]</code> ist, ohne Gleitkomma-Drift.',
	cardSafeHeading: 'Sicher von Grund auf',
	cardSafeHtml:
		'Es gibt keine Abhängigkeiten und keinen <code>unsafe</code>-Code, und keine Eingabe kann einen Panic auslösen. Fehler sind typisiert und nennen die Position des Problems.',
	quickStartHeading: 'Schnellstart',
	installLabel: 'Installationsbefehle',
	installLibrary: 'die Bibliothek',
	installCli: 'das ucum-Kommandozeilenwerkzeug',
	quickStartLabel: 'Rust-Schnellstartbeispiel',
	examplesHeading: 'Wie UCUM einen Ausdruck versteht',
	examplesIntroHtml:
		'Diese Spalten sind die Ausgabe des <code>ucum</code>-Binarys des Crates, beim Erstellen der Website erzeugt; Anzeigenamen und Fehlermeldungen sind daher auf Englisch. Kanonische Formen verwenden die Basiseinheiten von UCUM, daher wird die Masse in Gramm angegeben und das Mol ist eine reine Zahl (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Beispiele für UCUM-Ausdrücke',
	colExpression: 'Ausdruck',
	colDisplayName: 'Anzeigename',
	colCanonical: 'Kanonische Form',
	conversionsHeading: 'Umrechnungen',
	conversionsLabel: 'Beispiele für Umrechnungen',
	colFrom: 'Von',
	colTo: 'Nach',
	colResult: 'Ergebnis',
	errorsHeading: 'Fehler',
	errorsLabel: 'Beispiele für ungültige Ausdrücke',
	colError: 'Fehler',
	cliHeading: 'Kommandozeile',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installiert <code>ucum</code> mit den Unterbefehlen <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> und <code>license</code>.',
	cliLabel: 'Beispiele für die Kommandozeile',
	compareHeading: 'Andere UCUM-Crates',
	compareIntroHtml:
		'Der Name <code>ucum</code> auf crates.io gehört zu einer früheren, unvollständigen Implementierung. Dieses Crate wird deshalb als <code>ucum-rust</code> veröffentlicht und als <code>ucum_rust</code> importiert.',
	compareLabel: 'Vergleich der UCUM-Crates',
	colCrate: 'Crate',
	colStatus: 'Status (Dez. 2026)',
	colNotes: 'Hinweise',
	status1: '0.1.0, zuletzt veröffentlicht 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Teilweise: Einheitentabellen 6–23 und arbiträre Einheiten nicht implementiert; CeCILL-B',
	notes2Html: 'MIT; hängt von <code>thiserror</code> ab; liest das XML zur Build-Zeit mit <code>roxmltree</code>',
	notes3Html:
		'Apache-2.0; auf FHIRPath ausgerichtet; <code>rust_decimal</code>, CLI, WASM; rund ein Dutzend Abhängigkeiten',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; keine Abhängigkeiten; bettet die unveränderte offizielle Tabelle ein; besteht die vollständige funktionale Testsuite',
	licenseHeading: 'Lizenzierung',
	licenseAlertHeading: 'Die UCUM-Tabelle hat eine eigene Lizenz',
	licenseBodyHtml:
		'Der Code des Crates steht unter MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Die eingebettete UCUM-Tabelle ist das UCUM Work, Copyright Regenstrief Institute, Inc., und wird unverändert unter der <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> verwendet, die eine Weiterverbreitung erlaubt, nicht aber veränderte oder abgeleitete Fassungen der Tabelle. Das Crate verändert sie nie, und diese Website ebenso wenig: Ihr Einheitenbrowser zeigt die Tabelle so an, wie das Crate sie liest.',

	// Units page
	unitsHeading: 'UCUM-Einheiten',
	unitsIntroHtml:
		'Jedes Einheitenatom in UCUM {version} (Revision {date}), so wie das Crate <code>ucum-rust</code> sie liest. Bei Codes wird zwischen Groß- und Kleinschreibung unterschieden; einer <em>metrischen</em> Einheit lässt sich ein Präfix voranstellen, um sie zu skalieren (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Die kanonische Spalte wird vom Crate berechnet: eine Einheit, ausgedrückt in den Basiseinheiten von UCUM. Namen und Eigenschaften erscheinen so, wie die UCUM-Tabelle sie angibt, auf Englisch.',
	searchLabel: 'Einheiten nach Code, Name, Symbol oder Eigenschaft suchen',
	searchPlaceholder: 'Suche: inch, mm[Hg], pressure…',
	filterKind: 'Nach Art filtern',
	allKinds: 'Alle Arten',
	filterProperty: 'Nach Eigenschaft filtern',
	allProperties: 'Alle Eigenschaften',
	showing: '{n} von {total} angezeigt',
	kindBase: 'Basis',
	kindDerived: 'abgeleitet',
	kindSpecial: 'speziell',
	kindArbitrary: 'arbiträr',
	unitsTableLabel: 'UCUM-Einheitenatome',
	colCode: 'Code',
	colName: 'Name',
	colProperty: 'Eigenschaft',
	colKind: 'Art',
	colMetric: 'Metrisch',
	colDefinition: 'Definition',
	colCanonicalShort: 'Kanonisch',
	yes: 'ja',
	no: 'nein',
	noMatch: 'Keine passende Einheit. Versuchen Sie einen Namen wie „liter“ oder eine Eigenschaft wie „mass“.',
	prefixesHeading: 'Präfixe',
	prefixesIntroHtml:
		'Präfixe gelten nur für metrische Einheiten. Der Exponent gilt für beide: <code>cm3</code> ist 10<sup>−6</sup> m³.',
	prefixesLabel: 'UCUM-Präfixe',
	colCaseInsensitive: 'Ohne Groß-/Kleinschreibung',
	colSymbol: 'Symbol',
	colValue: 'Wert',
	aboutHeading: 'Über diese Daten',
	aboutAlertHeading: 'Aus der UCUM-Tabelle übernommen',
	aboutBodyHtml:
		'Spezielle Einheiten liegen auf Nicht-Verhältnisskalen und haben kein kanonisches Vielfaches; arbiträre Einheiten sind eigene Dimensionen. Wie jede behandelt wird, steht in der <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">Spezifikation</a> des Crates.'
};

const PT: Partial<Strings> = {
	siteTitle: 'ucum-rust — unidades de medida UCUM para Rust',
	unitsTitle: 'Unidades UCUM — ucum-rust',
	metaHome:
		'ucum-rust: o Código Unificado para Unidades de Medida (UCUM) para Rust. Analise, valide, canonicalize e converta expressões de unidades, incluindo unidades especiais e arbitrárias. Zero dependências.',
	metaUnits:
		'Explore todos os átomos de unidade e prefixos da UCUM: códigos, nomes, propriedades, definições e formas canônicas, como calculados pelo crate ucum-rust.',
	skipToContent: 'Ir para o conteúdo',
	brandTagline: 'UCUM para Rust',
	siteHeader: 'Cabeçalho do site',
	siteFooter: 'Rodapé do site',
	navPrimary: 'Principal',
	navOverview: 'Visão geral',
	navUnits: 'Unidades',
	navApiDocs: 'Documentação da API',
	pickerTheme: 'Tema de cores',
	pickerTextSize: 'Tamanho do texto',
	pickerShare: 'Compartilhar esta página',
	pickerLanguage: 'Idioma',
	shareCopyLink: 'Copiar link',
	shareCopied: 'Link copiado',
	shareCopyFailed: 'Não foi possível copiar o link',
	footerLicenseHtml:
		'Crate e site licenciados sob <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Criado com <a href="https://svelte.dev">SvelteKit</a> e o <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Dados das unidades: a tabela UCUM, versão {version} (revisão {date}), reproduzida sem modificações. Seu aviso de licença, no inglês original:',
	footerIndependent:
		'O ucum-rust é uma implementação independente. Não é afiliado à Regenstrief Institute, Inc. nem à The UCUM Organization, e não é endossado nem certificado por elas.',

	// Home page
	projectTags: 'Etiquetas do projeto',
	tagLanguage: 'Linguagem',
	tagStandard: 'Padrão',
	tagDependencies: 'Dependências',
	tagZeroDependencies: 'Zero dependências',
	tagLicense: 'Licença',
	ctaGitHub: 'Ver no GitHub',
	ctaUnits: 'Explorar as unidades',
	ctaDocs: 'Documentação da API',
	translations: 'Traduções:',
	featuresHeading: 'O que você recebe',
	statUnits: 'átomos de unidade',
	statPrefixes: 'prefixos',
	statSpecial: 'unidades especiais',
	statArbitrary: 'unidades arbitrárias',
	statDependencies: 'dependências',
	cardTableHeading: 'A tabela oficial completa',
	cardTableHtml:
		'O crate incorpora o <code>ucum-essence.xml</code> oficial (UCUM {version}, revisão {date}) byte a byte e pode carregar qualquer outra revisão em tempo de execução.',
	cardConformanceHeading: 'Testado quanto à conformidade',
	cardConformanceHtml:
		'Passa em todos os casos da suíte funcional de testes da UCUM: 558 casos de validação, além de nomes de exibição, conversões, multiplicação e divisão.',
	cardSpecialHeading: 'Unidades especiais',
	cardSpecialHtml:
		'Unidades em escalas não proporcionais são convertidas por meio de suas funções: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> e os demais bels, entre outras. O uso indevido, como <code>Cel/s</code>, é um erro tipado.',
	cardArbitraryHeading: 'Unidades arbitrárias',
	cardArbitraryHtml:
		'Unidades definidas por procedimento, como <code>[iU]</code> e <code>[CFU]</code>, são dimensões separadas; assim, <code>[iU]/L</code> converte-se em <code>[iU]/mL</code>, mas nunca em <code>[CFU]</code>.',
	cardExactHeading: 'Decimais exatos',
	cardExactHtml:
		'Os fatores decimais são combinados de forma exata; assim, <code>1 [in_i]</code> é exatamente <code>2.54 cm</code> e <code>1 [ft_i]</code> é exatamente <code>12 [in_i]</code>, sem deriva de ponto flutuante.',
	cardSafeHeading: 'Seguro por construção',
	cardSafeHtml:
		'Não há dependências nem código <code>unsafe</code>, e nenhuma entrada consegue causar um panic. Os erros são tipados e indicam a posição do problema.',
	quickStartHeading: 'Início rápido',
	installLabel: 'Comandos de instalação',
	installLibrary: 'a biblioteca',
	installCli: 'a ferramenta de linha de comando ucum',
	quickStartLabel: 'Exemplo de início rápido em Rust',
	examplesHeading: 'Como a UCUM interpreta uma expressão',
	examplesIntroHtml:
		"Estas colunas são a saída do binário <code>ucum</code> do crate, gerada quando o site é construído; por isso, os nomes de exibição e as mensagens de erro estão em inglês. As formas canônicas usam as unidades de base da UCUM, então a massa é expressa em gramas e o mol é um número puro (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Exemplos de expressões UCUM',
	colExpression: 'Expressão',
	colDisplayName: 'Nome de exibição',
	colCanonical: 'Forma canônica',
	conversionsHeading: 'Conversões',
	conversionsLabel: 'Exemplos de conversões',
	colFrom: 'De',
	colTo: 'Para',
	colResult: 'Resultado',
	errorsHeading: 'Erros',
	errorsLabel: 'Exemplos de expressões inválidas',
	colError: 'Erro',
	cliHeading: 'Linha de comando',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> instala o <code>ucum</code>, com os subcomandos <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> e <code>license</code>.',
	cliLabel: 'Exemplos de linha de comando',
	compareHeading: 'Outros crates da UCUM',
	compareIntroHtml:
		'O nome <code>ucum</code> no crates.io pertence a uma implementação anterior e parcial; por isso, este crate é publicado como <code>ucum-rust</code> e importado como <code>ucum_rust</code>.',
	compareLabel: 'Comparação dos crates da UCUM',
	colCrate: 'Crate',
	colStatus: 'Situação (dez. 2026)',
	colNotes: 'Observações',
	status1: '0.1.0, última versão em 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Parcial: as tabelas de unidades 6–23 e as unidades arbitrárias não estão implementadas; CeCILL-B',
	notes2Html: 'MIT; depende de <code>thiserror</code>; lê o XML com <code>roxmltree</code> em tempo de compilação',
	notes3Html:
		'Apache-2.0; voltado ao FHIRPath; <code>rust_decimal</code>, CLI, WASM; cerca de uma dúzia de dependências',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; zero dependências; incorpora a tabela oficial sem modificações; passa em toda a suíte funcional de testes',
	licenseHeading: 'Licenciamento',
	licenseAlertHeading: 'A tabela UCUM tem sua própria licença',
	licenseBodyHtml:
		'O código do crate é MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. A tabela UCUM incorporada é a obra UCUM (UCUM Work), copyright da Regenstrief Institute, Inc., usada sem modificações sob a <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, que permite a redistribuição, mas não versões modificadas ou derivadas da tabela. O crate nunca a edita, e este site também não: seu navegador de unidades exibe a tabela como o crate a lê.',

	// Units page
	unitsHeading: 'Unidades UCUM',
	unitsIntroHtml:
		'Todos os átomos de unidade da UCUM {version} (revisão {date}), como o crate <code>ucum-rust</code> os lê. Os códigos diferenciam maiúsculas de minúsculas; coloque um prefixo em uma unidade <em>métrica</em> para escalá-la (<code>mg</code>, <code>kPa</code>, <code>uL</code>). A coluna canônica é calculada pelo crate: a forma da unidade expressa nas unidades de base da UCUM. Os nomes e as propriedades são exibidos como a tabela UCUM os fornece, em inglês.',
	searchLabel: 'Pesquisar unidades por código, nome, símbolo ou propriedade',
	searchPlaceholder: 'Pesquisar: inch, mm[Hg], pressure…',
	filterKind: 'Filtrar por tipo',
	allKinds: 'Todos os tipos',
	filterProperty: 'Filtrar por propriedade',
	allProperties: 'Todas as propriedades',
	showing: 'Exibindo {n} de {total}',
	kindBase: 'base',
	kindDerived: 'derivada',
	kindSpecial: 'especial',
	kindArbitrary: 'arbitrária',
	unitsTableLabel: 'Átomos de unidade UCUM',
	colCode: 'Código',
	colName: 'Nome',
	colProperty: 'Propriedade',
	colKind: 'Tipo',
	colMetric: 'Métrica',
	colDefinition: 'Definição',
	colCanonicalShort: 'Canônica',
	yes: 'sim',
	no: 'não',
	noMatch: 'Nenhuma unidade corresponde. Tente um nome como “liter” ou uma propriedade como “mass”.',
	prefixesHeading: 'Prefixos',
	prefixesIntroHtml:
		'Os prefixos se aplicam apenas a unidades métricas. O expoente se aplica a ambos: <code>cm3</code> é 10<sup>−6</sup> m³.',
	prefixesLabel: 'Prefixos UCUM',
	colCaseInsensitive: 'Sem distinção de maiúsculas',
	colSymbol: 'Símbolo',
	colValue: 'Valor',
	aboutHeading: 'Sobre estes dados',
	aboutAlertHeading: 'Reproduzido da tabela UCUM',
	aboutBodyHtml:
		'As unidades especiais estão em escalas não proporcionais e não têm múltiplo canônico; as unidades arbitrárias são dimensões próprias. Consulte a <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">especificação</a> do crate para saber como cada uma é tratada.'
};

const PT_PT: Partial<Strings> = {
	skipToContent: 'Saltar para o conteúdo',
	siteHeader: 'Cabeçalho do sítio',
	siteFooter: 'Rodapé do sítio',
	pickerTheme: 'Tema de cores',
	pickerShare: 'Partilhar esta página',
	shareCopyLink: 'Copiar ligação',
	shareCopied: 'Ligação copiada',
	shareCopyFailed: 'Não foi possível copiar a ligação',
	footerLicenseHtml:
		'Crate e sítio licenciados sob <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Desenvolvido com <a href="https://svelte.dev">SvelteKit</a> e o <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerIndependent:
		'O ucum-rust é uma implementação independente. Não é afiliado à Regenstrief Institute, Inc. nem à The UCUM Organization, nem por elas aprovado ou certificado.',
	projectTags: 'Etiquetas do projeto',
	ctaGitHub: 'Ver no GitHub',
	featuresHeading: 'O que obtém',
	cardTableHtml:
		'O crate incorpora o <code>ucum-essence.xml</code> oficial (UCUM {version}, revisão {date}) byte a byte e pode carregar qualquer outra revisão em tempo de execução.',
	cardSpecialHtml:
		'As unidades em escalas não proporcionais são convertidas através das suas funções: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> e os restantes bels, entre outras. A utilização indevida, como <code>Cel/s</code>, é um erro tipado.',
	cardArbitraryHtml:
		'As unidades definidas por procedimento, como <code>[iU]</code> e <code>[CFU]</code>, são dimensões separadas; assim, <code>[iU]/L</code> converte-se em <code>[iU]/mL</code>, mas nunca em <code>[CFU]</code>.',
	cardSafeHtml:
		'Não há dependências nem código <code>unsafe</code>, e nenhuma entrada consegue provocar um panic. Os erros são tipados e indicam a posição do problema.',
	installCli: 'a ferramenta de linha de comandos ucum',
	examplesIntroHtml:
		"Estas colunas são a saída do binário <code>ucum</code> do crate, gerada quando o sítio é construído; por isso, os nomes de exibição e as mensagens de erro estão em inglês. As formas canónicas usam as unidades de base da UCUM, pelo que a massa é expressa em gramas e a mole é um número puro (6.02214076 × 10<sup>23</sup>).",
	colCanonical: 'Forma canónica',
	cliHeading: 'Linha de comandos',
	cliLabel: 'Exemplos de linha de comandos',
	notes3Html:
		'Apache-2.0; orientado para o FHIRPath; <code>rust_decimal</code>, CLI, WASM; cerca de uma dúzia de dependências',
	licenseAlertHeading: 'A tabela UCUM tem a sua própria licença',
	licenseBodyHtml:
		'O código do crate é MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. A tabela UCUM incorporada é a obra UCUM (UCUM Work), copyright da Regenstrief Institute, Inc., usada sem modificações ao abrigo da <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, que permite a redistribuição, mas não versões modificadas ou derivadas da tabela. O crate nunca a edita, nem este sítio, cujo navegador de unidades apresenta a tabela tal como o crate a lê.',
	unitsIntroHtml:
		'Todos os átomos de unidade da UCUM {version} (revisão {date}), tal como o crate <code>ucum-rust</code> os lê. Os códigos distinguem maiúsculas de minúsculas; coloque um prefixo numa unidade <em>métrica</em> para a escalar (<code>mg</code>, <code>kPa</code>, <code>uL</code>). A coluna canónica é calculada pelo crate: a forma da unidade expressa nas unidades de base da UCUM. Os nomes e as propriedades são apresentados tal como a tabela UCUM os fornece, em inglês.',
	searchLabel: 'Pesquisar unidades por código, nome, símbolo ou propriedade',
	showing: 'A mostrar {n} de {total}',
	colCanonicalShort: 'Canónica',
	prefixesIntroHtml:
		'Os prefixos aplicam-se apenas a unidades métricas. O expoente aplica-se a ambos: <code>cm3</code> é 10<sup>−6</sup> m³.',
	aboutBodyHtml:
		'As unidades especiais estão em escalas não proporcionais e não têm múltiplo canónico; as unidades arbitrárias são dimensões próprias. Consulte a <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">especificação</a> do crate para saber como cada uma é tratada.',
	metaUnits:
		'Explore todos os átomos de unidade e prefixos da UCUM: códigos, nomes, propriedades, definições e formas canónicas, tal como calculados pelo crate ucum-rust.'
};

const UR: Partial<Strings> = {
	siteTitle: 'ucum-rust — Rust کے لیے UCUM اکائیاں',
	unitsTitle: 'UCUM اکائیاں — ucum-rust',
	metaHome:
		'ucum-rust: Rust کے لیے یونیفائیڈ کوڈ فار یونٹس آف میژر (UCUM)۔ اکائیوں کے اظہارات کو پارس، تصدیق، کینونیکل شکل میں تبدیل اور کنورٹ کریں، بشمول خصوصی اور من مانی اکائیاں۔ صفر انحصاریاں۔',
	metaUnits:
		'UCUM کے تمام یونٹ ایٹم اور سابقے براؤز کریں: کوڈ، نام، خصوصیات، تعریفیں اور کینونیکل شکلیں، جیسا کہ ucum-rust crate نے حساب لگایا۔',
	skipToContent: 'مواد پر جائیں',
	brandTagline: 'Rust کے لیے UCUM',
	siteHeader: 'سائٹ ہیڈر',
	siteFooter: 'سائٹ فوٹر',
	navPrimary: 'بنیادی',
	navOverview: 'جائزہ',
	navUnits: 'اکائیاں',
	navApiDocs: 'API دستاویزات',
	pickerTheme: 'رنگوں کی تھیم',
	pickerTextSize: 'متن کا سائز',
	pickerShare: 'یہ صفحہ شیئر کریں',
	pickerLanguage: 'زبان',
	shareCopyLink: 'لنک کاپی کریں',
	shareCopied: 'لنک کاپی ہو گیا',
	shareCopyFailed: 'لنک کاپی نہیں ہو سکا',
	footerLicenseHtml:
		'Crate اور سائٹ <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> کے تحت لائسنس یافتہ ہیں · <a href="https://svelte.dev">SvelteKit</a> اور <a href="https://lilydesignsystem.github.io/">Lily Design System</a> سے تیار کردہ',
	footerData:
		'اکائیوں کا ڈیٹا: UCUM جدول، ورژن {version} (ترمیم {date})، بلا ترمیم شائع کیا گیا۔ اس کا لائسنس نوٹس، اصل انگریزی میں:',
	footerIndependent:
		'ucum-rust ایک آزاد نفاذ ہے۔ اس کا Regenstrief Institute, Inc. یا The UCUM Organization سے کوئی الحاق نہیں، نہ ان کی طرف سے تائید یا توثیق ہے۔',

	// Home page
	projectTags: 'پروجیکٹ ٹیگز',
	tagLanguage: 'زبان',
	tagStandard: 'معیار',
	tagDependencies: 'انحصاریاں',
	tagZeroDependencies: 'صفر انحصاریاں',
	tagLicense: 'لائسنس',
	ctaGitHub: 'GitHub پر دیکھیں',
	ctaUnits: 'اکائیاں براؤز کریں',
	ctaDocs: 'API دستاویزات',
	translations: 'تراجم:',
	featuresHeading: 'آپ کو کیا ملتا ہے',
	statUnits: 'یونٹ ایٹم',
	statPrefixes: 'سابقے',
	statSpecial: 'خصوصی اکائیاں',
	statArbitrary: 'من مانی اکائیاں',
	statDependencies: 'انحصاریاں',
	cardTableHeading: 'مکمل، سرکاری جدول',
	cardTableHtml:
		'Crate سرکاری <code>ucum-essence.xml</code> (UCUM {version}، ترمیم {date}) کو بائٹ بہ بائٹ شامل کرتا ہے، اور رن ٹائم پر کوئی بھی دوسری ترمیم لوڈ کر سکتا ہے۔',
	cardConformanceHeading: 'مطابقت کے لیے جانچا گیا',
	cardConformanceHtml:
		'یہ UCUM کے فنکشنل ٹیسٹ سویٹ کے تمام کیسز پاس کرتا ہے: 558 تصدیقی کیسز، نیز ڈسپلے نام، کنورژن، ضرب اور تقسیم۔',
	cardSpecialHeading: 'خصوصی اکائیاں',
	cardSpecialHtml:
		'غیر تناسبی پیمانوں کی اکائیاں اپنے فنکشنز کے ذریعے کنورٹ ہوتی ہیں: <code>Cel</code>، <code>[degF]</code>، <code>[pH]</code>، <code>Np</code>، <code>B[SPL]</code> اور دیگر بیل، وغیرہ۔ غلط استعمال، جیسے <code>Cel/s</code>، ٹائپ شدہ غلطی ہے۔',
	cardArbitraryHeading: 'من مانی اکائیاں',
	cardArbitraryHtml:
		'طریقۂ کار سے متعین اکائیاں جیسے <code>[iU]</code> اور <code>[CFU]</code> الگ الگ جہتیں ہیں، اس لیے <code>[iU]/L</code> کنورٹ ہو کر <code>[iU]/mL</code> بنتا ہے لیکن <code>[CFU]</code> میں کبھی نہیں۔',
	cardExactHeading: 'درست اعشاریے',
	cardExactHtml:
		'اعشاری عوامل ٹھیک ٹھیک ملائے جاتے ہیں، اس لیے <code>1 [in_i]</code> عین <code>2.54 cm</code> ہے اور <code>1 [ft_i]</code> عین <code>12 [in_i]</code> ہے، بغیر فلوٹنگ پوائنٹ کے انحراف کے۔',
	cardSafeHeading: 'بناوٹ ہی سے محفوظ',
	cardSafeHtml:
		'کوئی انحصاری نہیں اور کوئی <code>unsafe</code> کوڈ نہیں، اور کوئی ان پٹ اسے پینک نہیں کر سکتا۔ غلطیاں ٹائپ شدہ ہیں اور مسئلے کی جگہ بتاتی ہیں۔',
	quickStartHeading: 'فوری آغاز',
	installLabel: 'انسٹالیشن کمانڈز',
	installLibrary: 'لائبریری',
	installCli: 'ucum کمانڈ لائن ٹول',
	quickStartLabel: 'Rust فوری آغاز کی مثال',
	examplesHeading: 'UCUM کسی اظہار کا کیا مطلب لیتا ہے',
	examplesIntroHtml:
		'یہ کالم crate کی <code>ucum</code> بائنری کا آؤٹ پٹ ہیں، جو سائٹ بناتے وقت تیار ہوتا ہے، اس لیے ڈسپلے نام اور غلطی کے پیغامات انگریزی میں ہیں۔ کینونیکل شکلیں UCUM کی بنیادی اکائیاں استعمال کرتی ہیں، اس لیے کمیت گرام میں ہے اور مول ایک خالص عدد ہے (6.02214076 × 10<sup>23</sup>)۔',
	examplesLabel: 'UCUM اظہارات کی مثالیں',
	colExpression: 'اظہار',
	colDisplayName: 'ڈسپلے نام',
	colCanonical: 'کینونیکل شکل',
	conversionsHeading: 'کنورژنز',
	conversionsLabel: 'کنورژن کی مثالیں',
	colFrom: 'سے',
	colTo: 'میں',
	colResult: 'نتیجہ',
	errorsHeading: 'غلطیاں',
	errorsLabel: 'غلط اظہارات کی مثالیں',
	colError: 'غلطی',
	cliHeading: 'کمانڈ لائن',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> <code>ucum</code> انسٹال کرتا ہے، جس کے ذیلی کمانڈز <code>validate</code>، <code>convert</code>، <code>canonical</code>، <code>commensurable</code>، <code>display</code>، <code>info</code>، <code>search</code>، <code>table</code> اور <code>license</code> ہیں۔',
	cliLabel: 'کمانڈ لائن کی مثالیں',
	compareHeading: 'دیگر UCUM crates',
	compareIntroHtml:
		'crates.io پر <code>ucum</code> نام ایک پرانے، جزوی نفاذ کا ہے، اس لیے یہ crate <code>ucum-rust</code> کے نام سے شائع ہوتا ہے اور <code>ucum_rust</code> کے نام سے امپورٹ ہوتا ہے۔',
	compareLabel: 'UCUM crates کا موازنہ',
	colCrate: 'Crate',
	colStatus: 'حیثیت (دسمبر 2026)',
	colNotes: 'نوٹس',
	status1: '0.1.0، آخری ریلیز 2020',
	status2: '0.1.0، 2026',
	status3: '0.9، 2026',
	notes1: 'جزوی: یونٹ جدول 6–23 اور من مانی اکائیاں نافذ نہیں؛ CeCILL-B',
	notes2Html:
		'MIT؛ <code>thiserror</code> پر منحصر؛ بلڈ کے وقت <code>roxmltree</code> سے XML پڑھتا ہے',
	notes3Html:
		'Apache-2.0؛ FHIRPath پر مرکوز؛ <code>rust_decimal</code>، CLI، WASM؛ تقریباً درجن بھر انحصاریاں',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only؛ صفر انحصاریاں؛ غیر ترمیم شدہ سرکاری جدول شامل کرتا ہے؛ مکمل فنکشنل ٹیسٹ سویٹ پاس کرتا ہے',
	licenseHeading: 'لائسنسنگ',
	licenseAlertHeading: 'UCUM جدول کا اپنا لائسنس ہے',
	licenseBodyHtml:
		'Crate کا کوڈ MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only ہے۔ شامل کردہ UCUM جدول UCUM Work ہے، جس کا کاپی رائٹ Regenstrief Institute, Inc. کے پاس ہے، اور جو <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a> کے تحت بلا ترمیم استعمال ہوتا ہے؛ یہ لائسنس دوبارہ تقسیم کی اجازت دیتا ہے لیکن جدول کے ترمیم شدہ یا مشتق ورژنز کی نہیں۔ Crate اس میں کبھی ترمیم نہیں کرتا، اور نہ ہی یہ سائٹ، جس کا یونٹ براؤزر جدول کو ویسے ہی دکھاتا ہے جیسے crate اسے پڑھتا ہے۔',

	// Units page
	unitsHeading: 'UCUM اکائیاں',
	unitsIntroHtml:
		'UCUM {version} (ترمیم {date}) کا ہر یونٹ ایٹم، جیسا کہ <code>ucum-rust</code> crate انہیں پڑھتا ہے۔ کوڈ بڑے چھوٹے حروف کے لحاظ سے حساس ہیں؛ کسی <em>میٹرک</em> اکائی کو اسکیل کرنے کے لیے اس کے آگے سابقہ لگائیں (<code>mg</code>، <code>kPa</code>، <code>uL</code>)۔ کینونیکل کالم crate حساب کرتا ہے: اکائی کے برابر، UCUM کی بنیادی اکائیوں میں۔ نام اور خصوصیات ویسے ہی دکھائی گئی ہیں جیسے UCUM جدول انہیں دیتا ہے، یعنی انگریزی میں۔',
	searchLabel: 'کوڈ، نام، علامت یا خصوصیت سے اکائیاں تلاش کریں',
	searchPlaceholder: 'تلاش: inch، mm[Hg]، pressure…',
	filterKind: 'قسم کے لحاظ سے فلٹر کریں',
	allKinds: 'تمام اقسام',
	filterProperty: 'خصوصیت کے لحاظ سے فلٹر کریں',
	allProperties: 'تمام خصوصیات',
	showing: '{total} میں سے {n} دکھائی جا رہی ہیں',
	kindBase: 'بنیادی',
	kindDerived: 'اخذ کردہ',
	kindSpecial: 'خصوصی',
	kindArbitrary: 'من مانی',
	unitsTableLabel: 'UCUM یونٹ ایٹم',
	colCode: 'کوڈ',
	colName: 'نام',
	colProperty: 'خصوصیت',
	colKind: 'قسم',
	colMetric: 'میٹرک',
	colDefinition: 'تعریف',
	colCanonicalShort: 'کینونیکل',
	yes: 'ہاں',
	no: 'نہیں',
	noMatch:
		'کوئی اکائی مطابقت نہیں رکھتی۔ “liter” جیسا کوئی نام یا “mass” جیسی کوئی خصوصیت آزمائیں۔',
	prefixesHeading: 'سابقے',
	prefixesIntroHtml:
		'سابقے صرف میٹرک اکائیوں پر لگتے ہیں۔ قوت نما دونوں پر لاگو ہوتا ہے: <code>cm3</code> کا مطلب 10<sup>−6</sup> m³ ہے۔',
	prefixesLabel: 'UCUM سابقے',
	colCaseInsensitive: 'حروف کی بڑائی سے بے نیاز',
	colSymbol: 'علامت',
	colValue: 'قدر',
	aboutHeading: 'اس ڈیٹا کے بارے میں',
	aboutAlertHeading: 'UCUM جدول سے بلا ترمیم نقل کیا گیا',
	aboutBodyHtml:
		'خصوصی اکائیاں غیر تناسبی پیمانوں پر ہیں اور ان کا کوئی کینونیکل ضرب نہیں ہوتا؛ من مانی اکائیاں اپنی الگ جہتیں ہیں۔ ہر ایک کے ساتھ کیسا سلوک ہوتا ہے، اس کے لیے crate کی <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> دیکھیں۔'
};

const DA: Partial<Strings> = {
	siteTitle: 'ucum-rust — UCUM-måleenheder til Rust',
	unitsTitle: 'UCUM-enheder — ucum-rust',
	metaHome:
		'ucum-rust: Unified Code for Units of Measure (UCUM) til Rust. Fortolk, valider, kanonisér og omregn enhedsudtryk, også særlige og vilkårlige enheder. Nul afhængigheder.',
	metaUnits:
		'Gennemse alle UCUM-enhedsatomer og -præfikser: koder, navne, egenskaber, definitioner og kanoniske former, som beregnet af ucum-rust-crate\'n.',
	skipToContent: 'Gå til indholdet',
	brandTagline: 'UCUM til Rust',
	siteHeader: 'Sidehoved',
	siteFooter: 'Sidefod',
	navPrimary: 'Primær',
	navOverview: 'Oversigt',
	navUnits: 'Enheder',
	navApiDocs: 'API-dokumentation',
	pickerTheme: 'Farvetema',
	pickerTextSize: 'Tekststørrelse',
	pickerShare: 'Del denne side',
	pickerLanguage: 'Sprog',
	shareCopyLink: 'Kopiér link',
	shareCopied: 'Link kopieret',
	shareCopyFailed: 'Linket kunne ikke kopieres',
	footerLicenseHtml:
		'Crate og website er licenseret under <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Bygget med <a href="https://svelte.dev">SvelteKit</a> og <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Enhedsdata: UCUM-tabellen, version {version} (revision {date}), gengivet uændret. Dens licensmeddelelse, på originalsproget engelsk:',
	footerIndependent:
		'ucum-rust er en uafhængig implementering. Den er ikke tilknyttet, godkendt eller certificeret af Regenstrief Institute, Inc. eller The UCUM Organization.',

	// Home page
	projectTags: 'Projektmærker',
	tagLanguage: 'Sprog',
	tagStandard: 'Standard',
	tagDependencies: 'Afhængigheder',
	tagZeroDependencies: 'Nul afhængigheder',
	tagLicense: 'Licens',
	ctaGitHub: 'Se på GitHub',
	ctaUnits: 'Gennemse enhederne',
	ctaDocs: 'API-dokumentation',
	translations: 'Oversættelser:',
	featuresHeading: 'Det får du',
	statUnits: 'enhedsatomer',
	statPrefixes: 'præfikser',
	statSpecial: 'særlige enheder',
	statArbitrary: 'vilkårlige enheder',
	statDependencies: 'afhængigheder',
	cardTableHeading: 'Den komplette, officielle tabel',
	cardTableHtml:
		'Crate\'n indlejrer den officielle <code>ucum-essence.xml</code> (UCUM {version}, revision {date}) byte for byte og kan indlæse enhver anden revision under kørsel.',
	cardConformanceHeading: 'Konformitetstestet',
	cardConformanceHtml:
		'Den består alle tilfælde i UCUM\'s funktionelle testsuite: 558 valideringstilfælde samt visningsnavne, omregninger, multiplikation og division.',
	cardSpecialHeading: 'Særlige enheder',
	cardSpecialHtml:
		'Enheder på ikke-forholdsskalaer omregnes via deres funktioner: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> og de andre bel-enheder med flere. Forkert brug, som <code>Cel/s</code>, giver en typet fejl.',
	cardArbitraryHeading: 'Vilkårlige enheder',
	cardArbitraryHtml:
		'Procedurebestemte enheder som <code>[iU]</code> og <code>[CFU]</code> er separate dimensioner, så <code>[iU]/L</code> omregnes til <code>[iU]/mL</code>, men aldrig til <code>[CFU]</code>.',
	cardExactHeading: 'Nøjagtige decimaler',
	cardExactHtml:
		'Decimale faktorer kombineres nøjagtigt, så <code>1 [in_i]</code> er præcis <code>2.54 cm</code>, og <code>1 [ft_i]</code> er præcis <code>12 [in_i]</code>, uden flydende-komma-afvigelser.',
	cardSafeHeading: 'Sikker fra grunden',
	cardSafeHtml:
		'Der er ingen afhængigheder og ingen <code>unsafe</code>-kode, og intet input kan få den til at gå i panic. Fejl er typede og angiver problemets position.',
	quickStartHeading: 'Kom i gang',
	installLabel: 'Installationskommandoer',
	installLibrary: 'biblioteket',
	installCli: 'kommandolinjeværktøjet ucum',
	quickStartLabel: 'Rust-eksempel til at komme i gang',
	examplesHeading: 'Hvad UCUM får ud af et udtryk',
	examplesIntroHtml:
		'Disse kolonner er output fra crate\'ns <code>ucum</code>-program, genereret når websitet bygges, så visningsnavne og fejlmeddelelser er på engelsk. Kanoniske former bruger UCUM\'s grundenheder, så masse angives i gram, og mol er et rent tal (6.02214076 × 10<sup>23</sup>).',
	examplesLabel: 'Eksempler på UCUM-udtryk',
	colExpression: 'Udtryk',
	colDisplayName: 'Visningsnavn',
	colCanonical: 'Kanonisk form',
	conversionsHeading: 'Omregninger',
	conversionsLabel: 'Eksempler på omregninger',
	colFrom: 'Fra',
	colTo: 'Til',
	colResult: 'Resultat',
	errorsHeading: 'Fejl',
	errorsLabel: 'Eksempler på ugyldige udtryk',
	colError: 'Fejl',
	cliHeading: 'Kommandolinje',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installerer <code>ucum</code> med underkommandoerne <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> og <code>license</code>.',
	cliLabel: 'Eksempler på kommandolinjen',
	compareHeading: 'Andre UCUM-crates',
	compareIntroHtml:
		'Navnet <code>ucum</code> på crates.io tilhører en tidligere, delvis implementering, så denne crate udgives som <code>ucum-rust</code> og importeres som <code>ucum_rust</code>.',
	compareLabel: 'Sammenligning af UCUM-crates',
	colCrate: 'Crate',
	colStatus: 'Status (dec. 2026)',
	colNotes: 'Noter',
	status1: '0.1.0, senest udgivet 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Delvis: enhedstabel 6–23 og vilkårlige enheder er ikke implementeret; CeCILL-B',
	notes2Html: 'MIT; afhænger af <code>thiserror</code>; læser XML med <code>roxmltree</code> ved bygning',
	notes3Html:
		'Apache-2.0; rettet mod FHIRPath; <code>rust_decimal</code>, CLI, WASM; omkring et dusin afhængigheder',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; nul afhængigheder; indlejrer den uændrede officielle tabel; består hele den funktionelle testsuite',
	licenseHeading: 'Licensering',
	licenseAlertHeading: 'UCUM-tabellen har sin egen licens',
	licenseBodyHtml:
		'Crate\'ns kode er MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. Den indlejrede UCUM-tabel er UCUM Work, ophavsret Regenstrief Institute, Inc., brugt uændret under <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, som tillader videredistribution, men ikke ændrede eller afledte versioner af tabellen. Crate\'n redigerer den aldrig, og det gør dette website heller ikke; dets enhedsbrowser viser tabellen, som crate\'n læser den.',

	// Units page
	unitsHeading: 'UCUM-enheder',
	unitsIntroHtml:
		'Alle enhedsatomer i UCUM {version} (revision {date}), som <code>ucum-rust</code>-crate\'n læser dem. Koder skelner mellem store og små bogstaver; sæt et præfiks foran en <em>metrisk</em> enhed for at skalere den (<code>mg</code>, <code>kPa</code>, <code>uL</code>). Den kanoniske kolonne beregnes af crate\'n: ét af enheden, i UCUM\'s grundenheder. Navne og egenskaber vises, som UCUM-tabellen angiver dem, på engelsk.',
	searchLabel: 'Søg efter enheder via kode, navn, symbol eller egenskab',
	searchPlaceholder: 'Søg: inch, mm[Hg], pressure…',
	filterKind: 'Filtrér efter art',
	allKinds: 'Alle arter',
	filterProperty: 'Filtrér efter egenskab',
	allProperties: 'Alle egenskaber',
	showing: 'Viser {n} af {total}',
	kindBase: 'grund',
	kindDerived: 'afledt',
	kindSpecial: 'særlig',
	kindArbitrary: 'vilkårlig',
	unitsTableLabel: 'UCUM-enhedsatomer',
	colCode: 'Kode',
	colName: 'Navn',
	colProperty: 'Egenskab',
	colKind: 'Art',
	colMetric: 'Metrisk',
	colDefinition: 'Definition',
	colCanonicalShort: 'Kanonisk',
	yes: 'ja',
	no: 'nej',
	noMatch: 'Ingen enhed passer. Prøv et navn som “liter” eller en egenskab som “mass”.',
	prefixesHeading: 'Præfikser',
	prefixesIntroHtml:
		'Præfikser gælder kun for metriske enheder. Eksponenten gælder for begge: <code>cm3</code> er 10<sup>−6</sup> m³.',
	prefixesLabel: 'UCUM-præfikser',
	colCaseInsensitive: 'Uden forskel på store/små bogstaver',
	colSymbol: 'Symbol',
	colValue: 'Værdi',
	aboutHeading: 'Om disse data',
	aboutAlertHeading: 'Gengivet fra UCUM-tabellen',
	aboutBodyHtml:
		'Særlige enheder ligger på ikke-forholdsskalaer og har intet kanonisk multiplum; vilkårlige enheder er dimensioner for sig. Se crate\'ns <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> for, hvordan hver især behandles.'
};

const IT: Partial<Strings> = {
	siteTitle: 'ucum-rust — unità di misura UCUM per Rust',
	unitsTitle: 'Unità UCUM — ucum-rust',
	metaHome:
		'ucum-rust: il Unified Code for Units of Measure (UCUM) per Rust. Analizza, convalida, canonicalizza e converti espressioni di unità, comprese le unità speciali e arbitrarie. Zero dipendenze.',
	metaUnits:
		'Esplora tutti gli atomi di unità e i prefissi UCUM: codici, nomi, proprietà, definizioni e forme canoniche, come calcolati dal crate ucum-rust.',
	skipToContent: 'Vai al contenuto',
	brandTagline: 'UCUM per Rust',
	siteHeader: 'Intestazione del sito',
	siteFooter: 'Piè di pagina del sito',
	navPrimary: 'Principale',
	navOverview: 'Panoramica',
	navUnits: 'Unità',
	navApiDocs: 'Documentazione API',
	pickerTheme: 'Tema colore',
	pickerTextSize: 'Dimensione del testo',
	pickerShare: 'Condividi questa pagina',
	pickerLanguage: 'Lingua',
	shareCopyLink: 'Copia il link',
	shareCopied: 'Link copiato',
	shareCopyFailed: 'Impossibile copiare il link',
	footerLicenseHtml:
		'Crate e sito con licenza <a href="https://github.com/ucum-rust/ucum-rust/blob/main/LICENSE.md">MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only</a> · Realizzato con <a href="https://svelte.dev">SvelteKit</a> e il <a href="https://lilydesignsystem.github.io/">Lily Design System</a>',
	footerData:
		'Dati delle unità: la tabella UCUM, versione {version} (revisione {date}), riprodotta senza modifiche. Il relativo avviso di licenza, nell\'inglese originale:',
	footerIndependent:
		'ucum-rust è un\'implementazione indipendente. Non è affiliato a Regenstrief Institute, Inc. né a The UCUM Organization, né da essi approvato o certificato.',

	// Home page
	projectTags: 'Tag del progetto',
	tagLanguage: 'Linguaggio',
	tagStandard: 'Standard',
	tagDependencies: 'Dipendenze',
	tagZeroDependencies: 'Zero dipendenze',
	tagLicense: 'Licenza',
	ctaGitHub: 'Vedi su GitHub',
	ctaUnits: 'Sfoglia le unità',
	ctaDocs: 'Documentazione API',
	translations: 'Traduzioni:',
	featuresHeading: 'Cosa ottieni',
	statUnits: 'atomi di unità',
	statPrefixes: 'prefissi',
	statSpecial: 'unità speciali',
	statArbitrary: 'unità arbitrarie',
	statDependencies: 'dipendenze',
	cardTableHeading: 'La tabella ufficiale completa',
	cardTableHtml:
		'Il crate incorpora il file ufficiale <code>ucum-essence.xml</code> (UCUM {version}, revisione {date}) byte per byte e può caricare qualsiasi altra revisione in fase di esecuzione.',
	cardConformanceHeading: 'Testato per la conformità',
	cardConformanceHtml:
		'Supera ogni caso della suite di test funzionali di UCUM: 558 casi di convalida, più nomi visualizzati, conversioni, moltiplicazioni e divisioni.',
	cardSpecialHeading: 'Unità speciali',
	cardSpecialHtml:
		'Le unità su scale non proporzionali si convertono tramite le rispettive funzioni: <code>Cel</code>, <code>[degF]</code>, <code>[pH]</code>, <code>Np</code>, <code>B[SPL]</code> e gli altri bel, e altre ancora. Un uso scorretto, come <code>Cel/s</code>, è un errore tipizzato.',
	cardArbitraryHeading: 'Unità arbitrarie',
	cardArbitraryHtml:
		'Le unità definite da una procedura, come <code>[iU]</code> e <code>[CFU]</code>, sono dimensioni distinte: <code>[iU]/L</code> si converte in <code>[iU]/mL</code> ma mai in <code>[CFU]</code>.',
	cardExactHeading: 'Decimali esatti',
	cardExactHtml:
		'I fattori decimali sono combinati in modo esatto, quindi <code>1 [in_i]</code> equivale esattamente a <code>2.54 cm</code> e <code>1 [ft_i]</code> esattamente a <code>12 [in_i]</code>, senza derive in virgola mobile.',
	cardSafeHeading: 'Sicuro per costruzione',
	cardSafeHtml:
		'Nessuna dipendenza, nessun codice <code>unsafe</code> e nessun input può causare un panic. Gli errori sono tipizzati e indicano la posizione del problema.',
	quickStartHeading: 'Avvio rapido',
	installLabel: 'Comandi di installazione',
	installLibrary: 'la libreria',
	installCli: 'lo strumento da riga di comando ucum',
	quickStartLabel: 'Esempio di avvio rapido in Rust',
	examplesHeading: 'Come UCUM interpreta un\'espressione',
	examplesIntroHtml:
		"Queste colonne sono l'output del binario <code>ucum</code> del crate, generato durante la compilazione del sito, quindi i nomi visualizzati e i messaggi di errore sono in inglese. Le forme canoniche usano le unità di base di UCUM, quindi la massa è in grammi e la mole è un numero puro (6.02214076 × 10<sup>23</sup>).",
	examplesLabel: 'Esempi di espressioni UCUM',
	colExpression: 'Espressione',
	colDisplayName: 'Nome visualizzato',
	colCanonical: 'Forma canonica',
	conversionsHeading: 'Conversioni',
	conversionsLabel: 'Esempi di conversioni',
	colFrom: 'Da',
	colTo: 'A',
	colResult: 'Risultato',
	errorsHeading: 'Errori',
	errorsLabel: 'Esempi di espressioni non valide',
	colError: 'Errore',
	cliHeading: 'Riga di comando',
	cliIntroHtml:
		'<code>cargo install ucum-rust</code> installa <code>ucum</code>, con i sottocomandi <code>validate</code>, <code>convert</code>, <code>canonical</code>, <code>commensurable</code>, <code>display</code>, <code>info</code>, <code>search</code>, <code>table</code> e <code>license</code>.',
	cliLabel: 'Esempi da riga di comando',
	compareHeading: 'Altri crate UCUM',
	compareIntroHtml:
		'Il nome <code>ucum</code> su crates.io appartiene a un\'implementazione precedente e parziale, quindi questo crate è pubblicato come <code>ucum-rust</code> e importato come <code>ucum_rust</code>.',
	compareLabel: 'Confronto tra i crate UCUM',
	colCrate: 'Crate',
	colStatus: 'Stato (dic. 2026)',
	colNotes: 'Note',
	status1: '0.1.0, ultima versione del 2020',
	status2: '0.1.0, 2026',
	status3: '0.9, 2026',
	notes1: 'Parziale: le tabelle di unità 6–23 e le unità arbitrarie non sono implementate; CeCILL-B',
	notes2Html: 'MIT; dipende da <code>thiserror</code>; legge l\'XML con <code>roxmltree</code> in fase di compilazione',
	notes3Html:
		'Apache-2.0; orientato a FHIRPath; <code>rust_decimal</code>, CLI, WASM; circa una dozzina di dipendenze',
	notes4:
		'MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only; zero dipendenze; incorpora la tabella ufficiale non modificata; supera l\'intera suite di test funzionali',
	licenseHeading: 'Licenze',
	licenseAlertHeading: 'La tabella UCUM ha una propria licenza',
	licenseBodyHtml:
		'Il codice del crate è MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only. La tabella UCUM incorporata è l\'UCUM Work, copyright Regenstrief Institute, Inc., usato senza modifiche ai sensi della <a href="https://unitsofmeasure.org/license">UCUM License, Version 1.1</a>, che consente la ridistribuzione ma non versioni modificate o derivate della tabella. Il crate non la modifica mai, e nemmeno questo sito, il cui browser delle unità mostra la tabella così come la legge il crate.',

	// Units page
	unitsHeading: 'Unità UCUM',
	unitsIntroHtml:
		'Tutti gli atomi di unità di UCUM {version} (revisione {date}), come li legge il crate <code>ucum-rust</code>. I codici distinguono tra maiuscole e minuscole; anteponi un prefisso a un\'unità <em>metrica</em> per scalarla (<code>mg</code>, <code>kPa</code>, <code>uL</code>). La colonna canonica è calcolata dal crate: un multiplo dell\'unità, espresso nelle unità di base di UCUM. Nomi e proprietà sono mostrati come li riporta la tabella UCUM, in inglese.',
	searchLabel: 'Cerca unità per codice, nome, simbolo o proprietà',
	searchPlaceholder: 'Cerca: inch, mm[Hg], pressure…',
	filterKind: 'Filtra per tipo',
	allKinds: 'Tutti i tipi',
	filterProperty: 'Filtra per proprietà',
	allProperties: 'Tutte le proprietà',
	showing: 'Visualizzate {n} di {total}',
	kindBase: 'di base',
	kindDerived: 'derivata',
	kindSpecial: 'speciale',
	kindArbitrary: 'arbitraria',
	unitsTableLabel: 'Atomi di unità UCUM',
	colCode: 'Codice',
	colName: 'Nome',
	colProperty: 'Proprietà',
	colKind: 'Tipo',
	colMetric: 'Metrica',
	colDefinition: 'Definizione',
	colCanonicalShort: 'Canonica',
	yes: 'sì',
	no: 'no',
	noMatch: 'Nessuna unità corrisponde. Prova un nome come “liter” o una proprietà come “mass”.',
	prefixesHeading: 'Prefissi',
	prefixesIntroHtml:
		'I prefissi si applicano solo alle unità metriche. L\'esponente si applica a entrambi: <code>cm3</code> è 10<sup>−6</sup> m³.',
	prefixesLabel: 'Prefissi UCUM',
	colCaseInsensitive: 'Senza distinzione maiuscole/minuscole',
	colSymbol: 'Simbolo',
	colValue: 'Valore',
	aboutHeading: 'Informazioni su questi dati',
	aboutAlertHeading: 'Riprodotti dalla tabella UCUM',
	aboutBodyHtml:
		'Le unità speciali sono su scale non proporzionali e non hanno un multiplo canonico; le unità arbitrarie sono dimensioni a sé. Consulta la <a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">specifica</a> del crate per come viene trattata ciascuna.'
};

const BY_LANGUAGE: Record<string, Partial<Strings>> = {
	zh: ZH,
	hi: HI,
	cy: CY,
	ar: AR,
	es: ES,
	fr: FR,
	ru: RU,
	bn: BN,
	id: ID,
	ja: JA,
	ko: KO,
	sw: SW,
	sv: SV,
	nl: NL,
	vi: VI,
	de: DE,
	pt: PT,
	ur: UR,
	da: DA,
	it: IT
};

/** Regional overrides, applied over the language's strings. */
const BY_LOCALE: Partial<Record<Locale, Partial<Strings>>> = {
	'en-gb': EN_GB,
	'en-001': EN_GB,
	'zh-tw': ZH_TW,
	'es-es': ES_ES,
	'fr-ca': FR_CA,
	'ru-by': RU_BY,
	'pt-pt': PT_PT
};

/** The strings for a locale; any key a translation lacks falls back to English. */
export function ui(locale: Locale): Strings {
	return {
		...EN,
		...(BY_LANGUAGE[locale.split('-')[0] ?? ''] ?? {}),
		...(BY_LOCALE[locale] ?? {})
	};
}

/** Fill `{name}` placeholders. */
export function fmt(text: string, values: Record<string, string | number>): string {
	return text.replace(/\{(\w+)\}/g, (match, key: string) =>
		key in values ? String(values[key]) : match
	);
}
