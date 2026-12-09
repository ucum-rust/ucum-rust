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

const BY_LANGUAGE: Record<string, Partial<Strings>> = {
	zh: ZH,
	hi: HI,
	cy: CY,
	ar: AR,
	es: ES,
	fr: FR,
	ru: RU
};

/** Regional overrides, applied over the language's strings. */
const BY_LOCALE: Partial<Record<Locale, Partial<Strings>>> = {
	'en-gb': EN_GB,
	'en-001': EN_GB,
	'zh-tw': ZH_TW,
	'es-es': ES_ES,
	'fr-ca': FR_CA,
	'ru-by': RU_BY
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
