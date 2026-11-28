//! Built-in function catalogue for the formula helper (batch 21).
//!
//! GENERATED FILE — do not edit by hand.
//! Source: ironcalc/IronCalc: webapp/IronCalc/src/components/FormulaHelper/functions.json
//! Regenerate with: `python scripts/gen_formula_data.py`
//!
//! `ironcalc_base` computes which function argument the cursor sits in, but it
//! ships no signatures, prose or examples; the web frontend keeps those in
//! `functions.json` beside its `FormulaHelper` component. This table mirrors
//! that file so the Rust popup can render the same cards.

/// One argument of a built-in function.
pub struct FnArg {
    /// Argument name as published upstream, without the optional marker.
    pub name: &'static str,
    /// Type hint shown next to the name ("number", "date", ...).
    pub ty: &'static str,
    /// One-line explanation of what the argument is for.
    pub desc: &'static str,
    /// Upstream marks an optional argument with a trailing `*`.
    pub optional: bool,
}

/// One entry of the catalogue.
pub struct FnInfo {
    /// Upper-case function name, e.g. `SUM`.
    pub name: &'static str,
    /// Numeric category used by the docs site (1..10).
    pub category: u8,
    /// Prose description shown under the signature.
    pub description: &'static str,
    /// Argument list, in order.
    pub args: &'static [FnArg],
    /// Usage examples, usually one or two sentences.
    pub examples: &'static [&'static str],
}

static ARGS_ABS: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value whose absolute value you want", optional: false },
];
static EXAMPLES_ABS: &[&str] = &[
    "=ABS(-5) returns 5.",
];

static ARGS_ACCRINT: &[FnArg] = &[
    FnArg { name: "issue", ty: "date", desc: "Issue date of the security", optional: false },
    FnArg { name: "first_interest", ty: "date", desc: "First interest date of the security", optional: false },
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "par", ty: "number", desc: "Face (par) value; defaults to 1000 if omitted", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Number of coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention: 0=US 30/360, 1=actual/actual, 2=actual/360, 3=actual/365, 4=European 30/360", optional: true },
];
static EXAMPLES_ACCRINT: &[&str] = &[
    "=ACCRINT(issue, first_interest, settlement, rate, par, frequency, basis) returns the accrued interest.",
];

static ARGS_ACCRINTM: &[FnArg] = &[
    FnArg { name: "issue", ty: "date", desc: "Issue date of the security", optional: false },
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "par", ty: "number", desc: "Face (par) value; defaults to 1000 if omitted", optional: true },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention: 0=US 30/360, 1=actual/actual, 2=actual/360, 3=actual/365, 4=European 30/360", optional: true },
];
static EXAMPLES_ACCRINTM: &[&str] = &[
    "=ACCRINTM(issue, settlement, rate, par, basis) returns the total interest earned.",
];

static ARGS_ACOS: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "A cosine value between -1 and 1", optional: false },
];
static EXAMPLES_ACOS: &[&str] = &[
    "=ACOS(0.5) returns π/3 ≈ 1.047 radians (60°).",
];

static ARGS_ACOSH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "A number greater than or equal to 1", optional: false },
];
static EXAMPLES_ACOSH: &[&str] = &[
    "=ACOSH(2) returns approximately 1.317.",
];

static ARGS_ACOT: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_ACOT: &[&str] = &[
    "=ACOT(1) returns π/4 ≈ 0.785 radians (45°).",
];

static ARGS_ACOTH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "A real number whose absolute value is greater than 1", optional: false },
];
static EXAMPLES_ACOTH: &[&str] = &[
    "=ACOTH(2) returns approximately 0.549.",
];

static ARGS_ADDRESS: &[FnArg] = &[
    FnArg { name: "row_num", ty: "integer", desc: "Row number for the cell reference (1 = row 1)", optional: false },
    FnArg { name: "col_num", ty: "integer", desc: "Column number for the cell reference (1 = column A)", optional: false },
    FnArg { name: "abs_num", ty: "integer", desc: "Reference type: 1=absolute, 2=row absolute/col relative, 3=row relative/col absolute, 4=relative", optional: true },
    FnArg { name: "a1", ty: "logical", desc: "TRUE or omitted for A1 style; FALSE for R1C1 style", optional: true },
    FnArg { name: "sheet_text", ty: "text", desc: "Sheet name to include in the address", optional: true },
];
static EXAMPLES_ADDRESS: &[&str] = &[
    "=ADDRESS(2, 3) returns \"$C$2\".",
];

static ARGS_AMORDEGRC: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Purchase cost of the asset", optional: false },
    FnArg { name: "date_purchased", ty: "date", desc: "Date the asset was bought", optional: false },
    FnArg { name: "first_period", ty: "date", desc: "End date of the first accounting period", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at the end of the asset's life", optional: false },
    FnArg { name: "period", ty: "integer", desc: "Accounting period to depreciate, starting at 0", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual depreciation rate as a decimal", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Year basis: 0=360-day NASD (default), 1=actual, 3=365-day, 4=360-day European; 2 is not allowed", optional: true },
];
static EXAMPLES_AMORDEGRC: &[&str] = &[
    "=AMORDEGRC(10000, A2, B2, 1000, 1, 0.15) returns the second period's depreciation.",
];

static ARGS_AMORLINC: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Purchase cost of the asset", optional: false },
    FnArg { name: "date_purchased", ty: "date", desc: "Date the asset was bought", optional: false },
    FnArg { name: "first_period", ty: "date", desc: "End date of the first accounting period", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at the end of the asset's life", optional: false },
    FnArg { name: "period", ty: "integer", desc: "Accounting period to depreciate, starting at 0", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual depreciation rate as a decimal", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Year basis: 0=360-day NASD (default), 1=actual, 3=365-day, 4=360-day European; 2 is not allowed", optional: true },
];
static EXAMPLES_AMORLINC: &[&str] = &[
    "=AMORLINC(10000, A2, B2, 1000, 1, 0.15) returns the second period's depreciation.",
];

static ARGS_AND: &[FnArg] = &[
    FnArg { name: "logical1", ty: "logical", desc: "First condition to test", optional: false },
    FnArg { name: "logical2", ty: "logical", desc: "Second condition to test", optional: true },
    FnArg { name: "...", ty: "logical", desc: "Additional conditions to test", optional: false },
];
static EXAMPLES_AND: &[&str] = &[
    "=AND(A2>100, B2>0.2) returns TRUE only when both conditions hold.",
];

static ARGS_ARABIC: &[FnArg] = &[
    FnArg { name: "roman_text", ty: "text", desc: "A string containing a Roman numeral, e.g. \"XIV\"", optional: false },
];
static EXAMPLES_ARABIC: &[&str] = &[
    "=ARABIC(\"XIV\") returns 14.",
];

static ARGS_AREAS: &[FnArg] = &[
    FnArg { name: "reference", ty: "reference", desc: "A reference or multi-area selection whose area count you want", optional: false },
];
static EXAMPLES_AREAS: &[&str] = &[
    "=AREAS(A1:B2) returns 1.",
];

static ARGS_ARRAYTOTEXT: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "The array or range to convert to text", optional: false },
    FnArg { name: "format", ty: "integer", desc: "Format mode: 0=concise (default), 1=strict with delimiters", optional: true },
];
static EXAMPLES_ARRAYTOTEXT: &[&str] = &[
    "=ARRAYTOTEXT(A2:A5, 1) returns \"{value1,value2,value3,value4}\".",
];

static ARGS_ASC: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "A string that may contain full-width characters", optional: false },
];
static EXAMPLES_ASC: &[&str] = &[
    "=ASC(\"ＡＢＣＤ\") returns the half-width \"ABCD\".",
];

static ARGS_ASIN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "A sine value between -1 and 1", optional: false },
];
static EXAMPLES_ASIN: &[&str] = &[
    "=ASIN(0.5) returns π/6 ≈ 0.524 radians (30°).",
];

static ARGS_ASINH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_ASINH: &[&str] = &[
    "=ASINH(1) returns approximately 0.881.",
];

static ARGS_ATAN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number representing the tangent", optional: false },
];
static EXAMPLES_ATAN: &[&str] = &[
    "=ATAN(1) returns π/4 ≈ 0.785 radians (45°).",
];

static ARGS_ATAN2: &[FnArg] = &[
    FnArg { name: "x_num", ty: "number", desc: "The x-coordinate of the point", optional: false },
    FnArg { name: "y_num", ty: "number", desc: "The y-coordinate of the point", optional: false },
];
static EXAMPLES_ATAN2: &[&str] = &[
    "=ATAN2(1, 1) returns π/4; =ATAN2(-1, 0) returns π (pointing left).",
];

static ARGS_ATANH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "A value strictly between -1 and 1", optional: false },
];
static EXAMPLES_ATANH: &[&str] = &[
    "=ATANH(0.5) returns approximately 0.549.",
];

static ARGS_AVEDEV: &[FnArg] = &[
    FnArg { name: "value1", ty: "number_or_range", desc: "First value or range to include", optional: false },
    FnArg { name: "value2", ty: "number_or_range", desc: "Second value or range to include", optional: true },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_AVEDEV: &[&str] = &[
    "=AVEDEV(A2:A20) returns the mean absolute deviation.",
];

static ARGS_AVERAGE: &[FnArg] = &[
    FnArg { name: "value1", ty: "number_or_range", desc: "First value or range to average", optional: false },
    FnArg { name: "value2", ty: "number_or_range", desc: "Additional values or ranges", optional: true },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_AVERAGE: &[&str] = &[
    "=AVERAGE(A2:A100) returns the mean of the range.",
];

static ARGS_AVERAGEA: &[FnArg] = &[
    FnArg { name: "value1", ty: "value_or_range", desc: "First value or range; text and FALSE count as 0, TRUE counts as 1", optional: false },
    FnArg { name: "value2", ty: "value_or_range", desc: "Additional values or ranges", optional: true },
    FnArg { name: "...", ty: "value_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_AVERAGEA: &[&str] = &[
    "=AVERAGEA(A2:A20) treats text and FALSE as 0.",
];

static ARGS_AVERAGEIF: &[FnArg] = &[
    FnArg { name: "range", ty: "range", desc: "Cells to evaluate against the criteria", optional: false },
    FnArg { name: "criteria", ty: "number_or_text", desc: "Condition to match, e.g. \">10\", \"East\" or 32", optional: false },
    FnArg { name: "average_range", ty: "range", desc: "Cells to average; if omitted, averages the cells in range", optional: true },
];
static EXAMPLES_AVERAGEIF: &[&str] = &[
    "=AVERAGEIF(B2:B100, \"Widgets\", C2:C100) averages C where B is \"Widgets\".",
];

static ARGS_AVERAGEIFS: &[FnArg] = &[
    FnArg { name: "avg_rng", ty: "range", desc: "Cells to average", optional: false },
    FnArg { name: "range1", ty: "range", desc: "First range to test against a condition", optional: true },
    FnArg { name: "criteria1", ty: "number_or_text", desc: "Condition to apply to range1", optional: true },
    FnArg { name: "range2", ty: "range", desc: "Additional ranges to test", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional criteria matching the extra ranges", optional: false },
];
static EXAMPLES_AVERAGEIFS: &[&str] = &[
    "=AVERAGEIFS(C2:C100, B2:B100, \"West\", D2:D100, \"Q1\") averages where both conditions are met.",
];

static ARGS_BASE: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Value to convert; must be a non-negative integer", optional: false },
    FnArg { name: "radix", ty: "integer", desc: "Target base between 2 and 36", optional: false },
    FnArg { name: "min_length", ty: "integer", desc: "Minimum character width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_BASE: &[&str] = &[
    "=BASE(255, 16) returns \"FF\"; =BASE(10, 2) returns \"1010\".",
];

static ARGS_BESSELI: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "order", ty: "number", desc: "The order of the Bessel function, n", optional: false },
];
static EXAMPLES_BESSELI: &[&str] = &[
    "=BESSELI(2.5, 1) returns I₁(2.5).",
];

static ARGS_BESSELJ: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "order", ty: "number", desc: "The order of the Bessel function, n", optional: false },
];
static EXAMPLES_BESSELJ: &[&str] = &[
    "=BESSELJ(2.5, 1) returns J₁(2.5).",
];

static ARGS_BESSELK: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "order", ty: "number", desc: "The order of the Bessel function, n", optional: false },
];
static EXAMPLES_BESSELK: &[&str] = &[
    "=BESSELK(2.5, 1) returns K₁(2.5).",
];

static ARGS_BESSELY: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "order", ty: "number", desc: "The order of the Bessel function, n", optional: false },
];
static EXAMPLES_BESSELY: &[&str] = &[
    "=BESSELY(2.5, 1) returns Y₁(2.5).",
];

static ARGS_BETA_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter alpha", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Shape parameter beta", optional: false },
    FnArg { name: "cumulative", ty: "boolean", desc: "TRUE for cumulative distribution, FALSE for probability density function", optional: false },
    FnArg { name: "a", ty: "number", desc: "Lower bound of the distribution; defaults to 0", optional: true },
    FnArg { name: "b", ty: "number", desc: "Upper bound of the distribution; defaults to 1", optional: true },
];
static EXAMPLES_BETA_DIST: &[&str] = &[
    "=BETA.DIST(0.4, 2, 5, TRUE) returns the cumulative probability at 0.4.",
];

static ARGS_BETA_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter alpha", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Shape parameter beta", optional: false },
    FnArg { name: "a", ty: "number", desc: "Lower bound of the distribution; defaults to 0", optional: true },
    FnArg { name: "b", ty: "number", desc: "Upper bound of the distribution; defaults to 1", optional: true },
];
static EXAMPLES_BETA_INV: &[&str] = &[
    "=BETA.INV(0.95, 2, 5) returns the 95th percentile.",
];

static ARGS_BETADIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate, between A and B", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter alpha", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Shape parameter beta", optional: false },
    FnArg { name: "a", ty: "number", desc: "Lower bound; defaults to 0", optional: true },
    FnArg { name: "b", ty: "number", desc: "Upper bound; defaults to 1", optional: true },
];
static EXAMPLES_BETADIST: &[&str] = &[
    "=BETADIST(0.5, 2, 5) is equivalent to =BETA.DIST(0.5, 2, 5, TRUE).",
];

static ARGS_BETAINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter alpha", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Shape parameter beta", optional: false },
    FnArg { name: "a", ty: "number", desc: "Lower bound; defaults to 0", optional: true },
    FnArg { name: "b", ty: "number", desc: "Upper bound; defaults to 1", optional: true },
];
static EXAMPLES_BETAINV: &[&str] = &[
    "=BETAINV(0.5, 2, 5) is equivalent to =BETA.INV(0.5, 2, 5).",
];

static ARGS_BIN2DEC: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Binary string to convert, up to 10 digits", optional: false },
];
static EXAMPLES_BIN2DEC: &[&str] = &[
    "=BIN2DEC(\"1010\") returns 10.",
];

static ARGS_BIN2HEX: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Binary string to convert", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_BIN2HEX: &[&str] = &[
    "=BIN2HEX(\"11111111\") returns \"FF\".",
];

static ARGS_BIN2OCT: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Binary string to convert", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_BIN2OCT: &[&str] = &[
    "=BIN2OCT(\"111\") returns \"7\".",
];

static ARGS_BINOM_DIST: &[FnArg] = &[
    FnArg { name: "number_s", ty: "integer", desc: "Number of successes", optional: false },
    FnArg { name: "trials", ty: "integer", desc: "Total number of independent trials", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative probability up to number_s; FALSE for the exact probability", optional: false },
];
static EXAMPLES_BINOM_DIST: &[&str] = &[
    "=BINOM.DIST(3, 10, 0.5, FALSE) returns that exact probability.",
];

static ARGS_BINOM_DIST_RANGE: &[FnArg] = &[
    FnArg { name: "trials", ty: "integer", desc: "Total number of independent trials", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
    FnArg { name: "number_s", ty: "integer", desc: "Number of successes (lower bound of the range)", optional: false },
    FnArg { name: "number_s2", ty: "integer", desc: "Upper bound of the range; if omitted, returns the probability of exactly number_s successes", optional: true },
];
static EXAMPLES_BINOM_DIST_RANGE: &[&str] = &[
    "=BINOM.DIST.RANGE(10, 0.5, 3, 7) returns P(3 ≤ X ≤ 7) for 10 fair coin flips.",
];

static ARGS_BINOM_INV: &[FnArg] = &[
    FnArg { name: "trials", ty: "integer", desc: "Total number of independent trials", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Criterion value: the cumulative probability threshold, between 0 and 1", optional: false },
];
static EXAMPLES_BINOM_INV: &[&str] = &[
    "=BINOM.INV(10, 0.5, 0.75) returns the 75th-percentile count.",
];

static ARGS_BINOMDIST: &[FnArg] = &[
    FnArg { name: "number_s", ty: "integer", desc: "Number of successes", optional: false },
    FnArg { name: "trials", ty: "integer", desc: "Number of trials", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for cumulative distribution; FALSE for exact probability", optional: false },
];
static EXAMPLES_BINOMDIST: &[&str] = &[
    "=BINOMDIST(6, 10, 0.5, FALSE) is equivalent to =BINOM.DIST(6, 10, 0.5, FALSE).",
];

static ARGS_BITAND: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First non-negative integer", optional: false },
    FnArg { name: "number2", ty: "integer", desc: "Second non-negative integer", optional: false },
];
static EXAMPLES_BITAND: &[&str] = &[
    "=BITAND(12, 10) returns 8 (1100 AND 1010 = 1000).",
];

static ARGS_BITLSHIFT: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Non-negative integer to shift", optional: false },
    FnArg { name: "shift_amount", ty: "integer", desc: "Number of bit positions to shift left", optional: false },
];
static EXAMPLES_BITLSHIFT: &[&str] = &[
    "=BITLSHIFT(4, 2) returns 16.",
];

static ARGS_BITOR: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First non-negative integer", optional: false },
    FnArg { name: "number2", ty: "integer", desc: "Second non-negative integer", optional: false },
];
static EXAMPLES_BITOR: &[&str] = &[
    "=BITOR(12, 10) returns 14 (1100 OR 1010 = 1110).",
];

static ARGS_BITRSHIFT: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Non-negative integer to shift", optional: false },
    FnArg { name: "shift_amount", ty: "integer", desc: "Number of bit positions to shift right", optional: false },
];
static EXAMPLES_BITRSHIFT: &[&str] = &[
    "=BITRSHIFT(16, 2) returns 4.",
];

static ARGS_BITXOR: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First non-negative integer", optional: false },
    FnArg { name: "number2", ty: "integer", desc: "Second non-negative integer", optional: false },
];
static EXAMPLES_BITXOR: &[&str] = &[
    "=BITXOR(12, 10) returns 6 (1100 XOR 1010 = 0110).",
];

static ARGS_BYCOL: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to process, one column at a time", optional: false },
    FnArg { name: "lambda", ty: "function", desc: "LAMBDA that receives a single column and returns a scalar", optional: false },
];
static EXAMPLES_BYCOL: &[&str] = &[
    "=BYCOL(A1:D10, LAMBDA(col, SUM(col))) returns the sum of each of the four columns as a single row.",
];

static ARGS_BYROW: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to process, one row at a time", optional: false },
    FnArg { name: "function", ty: "function", desc: "LAMBDA that receives a single row and returns a scalar", optional: false },
];
static EXAMPLES_BYROW: &[&str] = &[
    "=BYROW(A1:D10, LAMBDA(row, MAX(row))) returns the row maximum for each of the 10 rows.",
];

static ARGS_CEILING: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round up", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Multiple to round up to", optional: false },
];
static EXAMPLES_CEILING: &[&str] = &[
    "=CEILING(4.3, 0.5) returns 4.5.",
];

static ARGS_CEILING_MATH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round up", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Rounding multiple; defaults to 1", optional: true },
    FnArg { name: "mode", ty: "integer", desc: "0 rounds negative numbers away from zero; 1 rounds them toward zero", optional: true },
];
static EXAMPLES_CEILING_MATH: &[&str] = &[
    "=CEILING.MATH(-4.3, 1) returns -4 (toward zero by default).",
];

static ARGS_CEILING_PRECISE: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round up", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Multiple to round up to; always rounds away from zero", optional: true },
];
static EXAMPLES_CEILING_PRECISE: &[&str] = &[
    "=CEILING.PRECISE(-4.3, 1) returns -4.",
];

static ARGS_CELL: &[FnArg] = &[
    FnArg { name: "info_type", ty: "text", desc: "Category of information to return, e.g. \"address\", \"format\", \"type\", \"width\"", optional: false },
    FnArg { name: "...", ty: "reference", desc: "Cell to inspect; defaults to the last changed cell if omitted", optional: false },
];
static EXAMPLES_CELL: &[&str] = &[
    "=CELL(\"address\", A1) returns \"$A$1\".",
];

static ARGS_CHAR: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Code point between 1 and 255 in the system character set", optional: false },
];
static EXAMPLES_CHAR: &[&str] = &[
    "=A2&CHAR(10)&B2 creates a two-line cell entry.",
];

static ARGS_CHIDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate (non-negative)", optional: false },
    FnArg { name: "degrees_freedom", ty: "integer", desc: "Degrees of freedom", optional: false },
];
static EXAMPLES_CHIDIST: &[&str] = &[
    "=CHIDIST(3.84, 1) is equivalent to =CHISQ.DIST.RT(3.84, 1).",
];

static ARGS_CHIINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Right-tail probability between 0 and 1", optional: false },
    FnArg { name: "degrees_freedom", ty: "integer", desc: "Degrees of freedom", optional: false },
];
static EXAMPLES_CHIINV: &[&str] = &[
    "=CHIINV(0.05, 1) is equivalent to =CHISQ.INV.RT(0.05, 1).",
];

static ARGS_CHISQ_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value at which to evaluate the distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability density function", optional: false },
];
static EXAMPLES_CHISQ_DIST: &[&str] = &[
    "=CHISQ.DIST(5, 3, TRUE) returns the left-tail CDF at 5 with 3 degrees of freedom.",
];

static ARGS_CHISQ_DIST_RT: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value at which to evaluate the distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom", optional: false },
];
static EXAMPLES_CHISQ_DIST_RT: &[&str] = &[
    "=CHISQ.DIST.RT(5, 3) returns the right-tail probability.",
];

static ARGS_CHISQ_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Left-tail probability between 0 and 1 associated with the chi-squared distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom", optional: false },
];
static EXAMPLES_CHISQ_INV: &[&str] = &[
    "=CHISQ.INV(0.95, 3) returns the 95th percentile with 3 degrees of freedom.",
];

static ARGS_CHISQ_INV_RT: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Right-tail probability between 0 and 1 associated with the chi-squared distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom", optional: false },
];
static EXAMPLES_CHISQ_INV_RT: &[&str] = &[
    "=CHISQ.INV.RT(0.05, 3) returns the critical value at the 5% level.",
];

static ARGS_CHISQ_TEST: &[FnArg] = &[
    FnArg { name: "actual_range", ty: "range", desc: "The range of observed frequencies to test against expected values", optional: false },
    FnArg { name: "expected_range", ty: "range", desc: "The range of expected frequencies; must have the same number of data points as actual_range", optional: false },
];
static EXAMPLES_CHISQ_TEST: &[&str] = &[
    "=CHISQ.TEST(actual_range, expected_range) returns the p-value.",
];

static ARGS_CHITEST: &[FnArg] = &[
    FnArg { name: "actual_range", ty: "range", desc: "Observed values", optional: false },
    FnArg { name: "expected_range", ty: "range", desc: "Expected values", optional: false },
];
static EXAMPLES_CHITEST: &[&str] = &[
    "=CHITEST(B2:C5, E2:F5) is equivalent to =CHISQ.TEST(B2:C5, E2:F5).",
];

static ARGS_CHOOSE: &[FnArg] = &[
    FnArg { name: "index_num", ty: "integer", desc: "1-based position of the value to return", optional: false },
    FnArg { name: "value1", ty: "any", desc: "First possible value", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional possible values", optional: false },
];
static EXAMPLES_CHOOSE: &[&str] = &[
    "=CHOOSE(2, \"Low\", \"Medium\", \"High\") returns \"Medium\".",
];

static ARGS_CHOOSECOLS: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Source array or range", optional: false },
    FnArg { name: "col_num1", ty: "integer", desc: "Index of the first column to include; negative counts from the end", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Additional column indices", optional: false },
];
static EXAMPLES_CHOOSECOLS: &[&str] = &[
    "=CHOOSECOLS(A1:D10, 3, 1) returns columns C and A of the table (in that order).",
];

static ARGS_CHOOSEROWS: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Source array or range", optional: false },
    FnArg { name: "row_num1", ty: "integer", desc: "Index of the first row to include; negative counts from the end", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Additional row indices", optional: false },
];
static EXAMPLES_CHOOSEROWS: &[&str] = &[
    "=CHOOSEROWS(A1:D10, 1, 5, 10) returns rows 1, 5, and 10.",
];

static ARGS_CLEAN: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to strip of non-printable characters", optional: false },
];
static EXAMPLES_CLEAN: &[&str] = &[
    "=CLEAN(A2) strips any control characters from the text.",
];

static ARGS_CODE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String whose first character's code point you want", optional: false },
];
static EXAMPLES_CODE: &[&str] = &[
    "=CODE(\"A\") returns 65.",
];

static ARGS_COLUMN: &[FnArg] = &[
    FnArg { name: "...", ty: "reference", desc: "Cell or range whose column number to return; uses the formula cell if omitted", optional: false },
];
static EXAMPLES_COLUMN: &[&str] = &[
    "=COLUMN(C5) returns 3.",
];

static ARGS_COLUMNS: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Range or array whose column count you want", optional: false },
];
static EXAMPLES_COLUMNS: &[&str] = &[
    "=COLUMNS(A1:E1) returns 5.",
];

static ARGS_COMBIN: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Total number of items", optional: false },
    FnArg { name: "number_chosen", ty: "integer", desc: "Number of items to choose, without regard to order", optional: false },
];
static EXAMPLES_COMBIN: &[&str] = &[
    "=COMBIN(10, 3) returns 120 (the number of ways to choose 3 from 10).",
];

static ARGS_COMBINA: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Total number of items", optional: false },
    FnArg { name: "number_chosen", ty: "integer", desc: "Number of items to choose, allowing repetition", optional: false },
];
static EXAMPLES_COMBINA: &[&str] = &[
    "=COMBINA(4, 2) returns 10.",
];

static ARGS_COMPLEX: &[FnArg] = &[
    FnArg { name: "real_num", ty: "number", desc: "Real part of the complex number", optional: false },
    FnArg { name: "i_num", ty: "number", desc: "Imaginary part of the complex number", optional: false },
    FnArg { name: "suffix", ty: "text", desc: "\"i\" or \"j\" as the imaginary unit suffix; defaults to \"i\"", optional: true },
];
static EXAMPLES_COMPLEX: &[&str] = &[
    "=COMPLEX(3, 4) returns \"3+4i\".",
];

static ARGS_CONCAT: &[FnArg] = &[
    FnArg { name: "text1", ty: "any", desc: "First value or range to join", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_CONCAT: &[&str] = &[
    "=CONCAT(A2, \" \", B2) joins first and last names with a space.",
];

static ARGS_CONCATENATE: &[FnArg] = &[
    FnArg { name: "text1", ty: "text", desc: "First string to join", optional: false },
    FnArg { name: "text2", ty: "text", desc: "Second string", optional: false },
    FnArg { name: "text3", ty: "text", desc: "Additional strings", optional: true },
];
static EXAMPLES_CONCATENATE: &[&str] = &[
    "=CONCATENATE(A2, \" \", B2).",
];

static ARGS_CONFIDENCE: &[FnArg] = &[
    FnArg { name: "alpha", ty: "number", desc: "Significance level; e.g. 0.05 for 95% confidence", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Population standard deviation", optional: false },
    FnArg { name: "size", ty: "integer", desc: "Sample size", optional: false },
];
static EXAMPLES_CONFIDENCE: &[&str] = &[
    "=CONFIDENCE(0.05, 2.5, 100) is equivalent to =CONFIDENCE.NORM(0.05, 2.5, 100).",
];

static ARGS_CONFIDENCE_NORM: &[FnArg] = &[
    FnArg { name: "alpha", ty: "number", desc: "Significance level; e.g. 0.05 for 95% confidence", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Population standard deviation", optional: false },
    FnArg { name: "size", ty: "integer", desc: "Sample size", optional: false },
];
static EXAMPLES_CONFIDENCE_NORM: &[&str] = &[
    "=CONFIDENCE.NORM(0.05, STDEV.P(A2:A100), COUNT(A2:A100)) returns the margin for a 95% confidence interval.",
];

static ARGS_CONFIDENCE_T: &[FnArg] = &[
    FnArg { name: "alpha", ty: "number", desc: "Significance level; e.g. 0.05 for 95% confidence", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Sample standard deviation", optional: false },
    FnArg { name: "size", ty: "integer", desc: "Sample size; must be greater than 1", optional: false },
];
static EXAMPLES_CONFIDENCE_T: &[&str] = &[
    "=CONFIDENCE.T(0.05, STDEV(A2:A20), 20) returns the margin for 20 data points.",
];

static ARGS_CONVERT: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to convert", optional: false },
    FnArg { name: "from_unit", ty: "text", desc: "Source unit abbreviation, e.g. \"kg\", \"mi\", \"C\"", optional: false },
    FnArg { name: "to_unit", ty: "text", desc: "Target unit abbreviation", optional: false },
];
static EXAMPLES_CONVERT: &[&str] = &[
    "=CONVERT(100, \"mi\", \"km\") returns the equivalent distance in kilometers.",
];

static ARGS_CORREL: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset", optional: false },
];
static EXAMPLES_CORREL: &[&str] = &[
    "=CORREL(A2:A100, B2:B100) returns the correlation coefficient.",
];

static ARGS_COS: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians", optional: false },
];
static EXAMPLES_COS: &[&str] = &[
    "=COS(PI()/3) returns 0.5 (cosine of 60°).",
];

static ARGS_COSH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_COSH: &[&str] = &[
    "=COSH(1) returns approximately 1.543.",
];

static ARGS_COT: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians; cannot be a multiple of π", optional: false },
];
static EXAMPLES_COT: &[&str] = &[
    "=COT(PI()/4) returns 1.",
];

static ARGS_COTH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Non-zero real number", optional: false },
];
static EXAMPLES_COTH: &[&str] = &[
    "=COTH(1) returns approximately 1.313.",
];

static ARGS_COUNT: &[FnArg] = &[
    FnArg { name: "value1", ty: "any", desc: "First value or range to count numeric entries in", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_COUNT: &[&str] = &[
    "=COUNT(A2:A100) returns how many cells in the range hold numbers.",
];

static ARGS_COUNTA: &[FnArg] = &[
    FnArg { name: "value1", ty: "any", desc: "First value or range to count non-empty entries in", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_COUNTA: &[&str] = &[
    "=COUNTA(A2:A100) counts all non-blank cells.",
];

static ARGS_COUNTBLANK: &[FnArg] = &[
    FnArg { name: "range", ty: "range", desc: "Range whose empty cells you want to count", optional: false },
];
static EXAMPLES_COUNTBLANK: &[&str] = &[
    "=COUNTBLANK(A2:A100) returns how many cells have no content.",
];

static ARGS_COUNTIF: &[FnArg] = &[
    FnArg { name: "range", ty: "range", desc: "Cells to evaluate against the condition", optional: false },
    FnArg { name: "criteria", ty: "any", desc: "Condition to match, e.g. \">10\" or \"apples\"", optional: false },
];
static EXAMPLES_COUNTIF: &[&str] = &[
    "=COUNTIF(B2:B100, \"West\") counts the \"West\" entries.",
];

static ARGS_COUNTIFS: &[FnArg] = &[
    FnArg { name: "range1", ty: "range", desc: "First range to evaluate", optional: false },
    FnArg { name: "criteria1", ty: "any", desc: "Condition for range1", optional: true },
    FnArg { name: "range2", ty: "range", desc: "Second range to evaluate", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional criteria for additional ranges", optional: false },
];
static EXAMPLES_COUNTIFS: &[&str] = &[
    "=COUNTIFS(B2:B100, \"West\", C2:C100, \">1000\") counts rows where region is West and sales exceed 1000.",
];

static ARGS_COUPDAYBS: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_COUPDAYBS: &[&str] = &[
    "=COUPDAYBS(A2, B2, 2, 0) returns the days elapsed in the coupon period at settlement.",
];

static ARGS_COUPDAYS: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_COUPDAYS: &[&str] = &[
    "=COUPDAYS(A2, B2, 2, 0) returns 180 for a semiannual bond on a 30/360 basis.",
];

static ARGS_COUPDAYSNC: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_COUPDAYSNC: &[&str] = &[
    "=COUPDAYSNC(A2, B2, 2, 0) returns the days remaining until the next coupon is paid.",
];

static ARGS_COUPNCD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention; accepted but not used", optional: true },
];
static EXAMPLES_COUPNCD: &[&str] = &[
    "=COUPNCD(A2, B2, 2) returns the date of the next coupon payment after settlement.",
];

static ARGS_COUPNUM: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention; accepted but not used", optional: true },
];
static EXAMPLES_COUPNUM: &[&str] = &[
    "=COUPNUM(A2, B2, 2) returns 10 for a semiannual bond with five years left to run.",
];

static ARGS_COUPPCD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention; accepted but not used", optional: true },
];
static EXAMPLES_COUPPCD: &[&str] = &[
    "=COUPPCD(A2, B2, 2) returns the date of the last coupon paid before settlement.",
];

static ARGS_COVAR: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset, same size as array1", optional: false },
];
static EXAMPLES_COVAR: &[&str] = &[
    "=COVAR(A2:A10, B2:B10) is equivalent to =COVARIANCE.P(A2:A10, B2:B10).",
];

static ARGS_COVARIANCE_P: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset (the full population)", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset, same size as array1", optional: false },
];
static EXAMPLES_COVARIANCE_P: &[&str] = &[
    "=COVARIANCE.P(A2:A100, B2:B100).",
];

static ARGS_COVARIANCE_S: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset (a sample)", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset, same size as array1", optional: false },
];
static EXAMPLES_COVARIANCE_S: &[&str] = &[
    "=COVARIANCE.S(A2:A50, B2:B50).",
];

static ARGS_CRITBINOM: &[FnArg] = &[
    FnArg { name: "trials", ty: "integer", desc: "Number of Bernoulli trials", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Criterion value between 0 and 1", optional: false },
];
static EXAMPLES_CRITBINOM: &[&str] = &[
    "=CRITBINOM(10, 0.5, 0.75) is equivalent to =BINOM.INV(10, 0.5, 0.75).",
];

static ARGS_CSC: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians; cannot be a multiple of π", optional: false },
];
static EXAMPLES_CSC: &[&str] = &[
    "=CSC(PI()/2) returns 1.",
];

static ARGS_CSCH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Non-zero real number", optional: false },
];
static EXAMPLES_CSCH: &[&str] = &[
    "=CSCH(1) returns approximately 0.851.",
];

static ARGS_CUMIPMT: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value of the loan", optional: false },
    FnArg { name: "start_period", ty: "integer", desc: "First period to include in the sum (1-based)", optional: false },
    FnArg { name: "end_period", ty: "integer", desc: "Last period to include in the sum", optional: false },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: false },
];
static EXAMPLES_CUMIPMT: &[&str] = &[
    "=CUMIPMT(rate, nper, pv, start_period, end_period, type) returns the total interest over that span.",
];

static ARGS_CUMPRINC: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value of the loan", optional: false },
    FnArg { name: "start_period", ty: "integer", desc: "First period to include (1-based)", optional: false },
    FnArg { name: "end_period", ty: "integer", desc: "Last period to include", optional: false },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: false },
];
static EXAMPLES_CUMPRINC: &[&str] = &[
    "=CUMPRINC(rate, nper, pv, 13, 24, 0) returns principal paid in months 13 through 24.",
];

static ARGS_DATE: &[FnArg] = &[
    FnArg { name: "year", ty: "integer", desc: "Four-digit year number", optional: false },
    FnArg { name: "month", ty: "integer", desc: "Month number (1-12); values outside this range roll over to adjacent months", optional: true },
    FnArg { name: "...", ty: "integer", desc: "Day number; values outside the valid range roll over similarly", optional: false },
];
static EXAMPLES_DATE: &[&str] = &[
    "=DATE(2025, 12, 31) returns December 31, 2025.",
];

static ARGS_DATEDIF: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Earlier date of the range", optional: false },
    FnArg { name: "end_date", ty: "date", desc: "Later date of the range", optional: false },
    FnArg { name: "unit", ty: "text", desc: "Interval to measure: \"Y\" years, \"M\" months, \"D\" days, \"MD\" days ignoring months, \"YM\" months ignoring years, \"YD\" days ignoring years", optional: false },
];
static EXAMPLES_DATEDIF: &[&str] = &[
    "=DATEDIF(B2, TODAY(), \"Y\") returns a person's age in whole years.",
];

static ARGS_DATEVALUE: &[FnArg] = &[
    FnArg { name: "date_text", ty: "text", desc: "Date expressed as a recognisable text string, e.g. \"Jan 15, 2025\"", optional: false },
];
static EXAMPLES_DATEVALUE: &[&str] = &[
    "=DATEVALUE(\"2025-01-15\") returns the serial number for that date.",
];

static ARGS_DAVERAGE: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full range including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column header name or 1-based column index", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Range specifying the filter conditions", optional: false },
];
static EXAMPLES_DAVERAGE: &[&str] = &[
    "=DAVERAGE(A1:D100, \"Sales\", F1:F2) Average of values in the column 'Sales' satisfying the criteria in F1:F2.",
];

static ARGS_DAY: &[FnArg] = &[
    FnArg { name: "date", ty: "date", desc: "Date value from which to extract the day number (1-31)", optional: false },
];
static EXAMPLES_DAY: &[&str] = &[
    "=DAY(A2) returns 15 if A2 contains January 15, 2025.",
];

static ARGS_DAYS: &[FnArg] = &[
    FnArg { name: "end_date", ty: "date", desc: "The later date", optional: false },
    FnArg { name: "start_date", ty: "date", desc: "The earlier date", optional: false },
];
static EXAMPLES_DAYS: &[&str] = &[
    "=DAYS(B2, A2) returns how many days elapsed between the date in A2 and the date in B2.",
];

static ARGS_DAYS360: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Start of the period", optional: false },
    FnArg { name: "end_date", ty: "date", desc: "End of the period", optional: false },
    FnArg { name: "method", ty: "logical", desc: "FALSE or omitted for the US convention; TRUE for the European convention", optional: true },
];
static EXAMPLES_DAYS360: &[&str] = &[
    "=DAYS360(A2, B2) returns the day count under the 30/360 assumption.",
];

static ARGS_DB: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Initial cost of the asset", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at the end of its life", optional: false },
    FnArg { name: "life", ty: "integer", desc: "Number of periods in the asset's useful life", optional: false },
    FnArg { name: "period", ty: "integer", desc: "Period to calculate depreciation for", optional: false },
    FnArg { name: "month", ty: "integer", desc: "Months in the first year; defaults to 12", optional: true },
];
static EXAMPLES_DB: &[&str] = &[
    "=DB(cost, salvage, life, period) returns the depreciation charge for that period.",
];

static ARGS_DCOUNT: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full range including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to count, by header name or 1-based index", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Range specifying the filter conditions", optional: false },
];
static EXAMPLES_DCOUNT: &[&str] = &[
    "=DCOUNT(A1:D50, \"Salary\", G1:G2) counts rows with numeric salaries matching your criteria.",
];

static ARGS_DCOUNTA: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full range including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to count non-empty entries in", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Range specifying the filter conditions", optional: false },
];
static EXAMPLES_DCOUNTA: &[&str] = &[
    "=DCOUNTA(A1:D50, \"Name\", G1:G2) counts all non-blank name entries matching your filter.",
];

static ARGS_DDB: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Initial cost of the asset", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at end of useful life", optional: false },
    FnArg { name: "life", ty: "integer", desc: "Number of periods in the asset's useful life", optional: false },
    FnArg { name: "period", ty: "integer", desc: "Period to calculate depreciation for", optional: false },
    FnArg { name: "factor", ty: "number", desc: "Depreciation rate multiplier; defaults to 2 for double-declining balance", optional: true },
];
static EXAMPLES_DDB: &[&str] = &[
    "=DDB(cost, salvage, life, period, 2) applies double the straight-line rate.",
];

static ARGS_DEC2BIN: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Decimal value to convert; must be between -512 and 511", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_DEC2BIN: &[&str] = &[
    "=DEC2BIN(10) returns \"1010\".",
];

static ARGS_DEC2HEX: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Decimal value to convert", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_DEC2HEX: &[&str] = &[
    "=DEC2HEX(255) returns \"FF\".",
];

static ARGS_DEC2OCT: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Decimal value to convert; must be between -536870912 and 536870911", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_DEC2OCT: &[&str] = &[
    "=DEC2OCT(8) returns \"10\".",
];

static ARGS_DECIMAL: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "String representation of the number in the given base", optional: false },
    FnArg { name: "radix", ty: "integer", desc: "Base of the input number, between 2 and 36", optional: false },
];
static EXAMPLES_DECIMAL: &[&str] = &[
    "=DECIMAL(\"FF\", 16) returns 255; =DECIMAL(\"1010\", 2) returns 10.",
];

static ARGS_DEGREES: &[FnArg] = &[
    FnArg { name: "angle", ty: "number", desc: "Angle in radians to convert to degrees", optional: false },
];
static EXAMPLES_DEGREES: &[&str] = &[
    "=DEGREES(PI()) returns 180.",
];

static ARGS_DELTA: &[FnArg] = &[
    FnArg { name: "number1", ty: "number", desc: "First value", optional: false },
    FnArg { name: "number2", ty: "number", desc: "Second value to compare against; defaults to 0", optional: true },
];
static EXAMPLES_DELTA: &[&str] = &[
    "=DELTA(5, 5) returns 1; =DELTA(5, 6) returns 0.",
];

static ARGS_DEVSQ: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_DEVSQ: &[&str] = &[
    "=DEVSQ(A2:A20).",
];

static ARGS_DGET: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full range including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column header name or 1-based column index", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Range specifying the filter conditions", optional: false },
];
static EXAMPLES_DGET: &[&str] = &[
    "=DGET(A1:D50, \"Phone\", G1:G2) returns the phone number of the one employee matching your criteria.",
];

static ARGS_DISC: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_DISC: &[&str] = &[
    "=DISC(A2, B2, 97.5, 100, 0) returns the discount rate for a T-bill.",
];

static ARGS_DMAX: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to find the maximum in", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DMAX: &[&str] = &[
    "=DMAX(A1:D100, \"Amount\", F1:F2) returns the largest matching sale.",
];

static ARGS_DMIN: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to find the minimum in", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DMIN: &[&str] = &[
    "=DMIN(A1:D100, \"Amount\", F1:F2) returns the smallest matching sale.",
];

static ARGS_DOLLAR: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to format as a currency text string", optional: false },
    FnArg { name: "decimals", ty: "integer", desc: "Number of decimal places; negative rounds left of the decimal point", optional: false },
];
static EXAMPLES_DOLLAR: &[&str] = &[
    "=DOLLAR(1234.5, 2) returns \"$1,234.50\".",
];

static ARGS_DOLLARDE: &[FnArg] = &[
    FnArg { name: "fractional_dollar", ty: "number", desc: "Price in the form integer.fraction, e.g. 1.02 means 1 and 2/n", optional: false },
    FnArg { name: "fraction", ty: "integer", desc: "Denominator of the fractional part", optional: false },
];
static EXAMPLES_DOLLARDE: &[&str] = &[
    "=DOLLARDE(1.02, 32) returns 1.0625.",
];

static ARGS_DOLLARFR: &[FnArg] = &[
    FnArg { name: "decimal_dollar", ty: "number", desc: "Standard decimal price to convert", optional: false },
    FnArg { name: "fraction", ty: "integer", desc: "Denominator to use in the fractional representation", optional: false },
];
static EXAMPLES_DOLLARFR: &[&str] = &[
    "=DOLLARFR(1.0625, 32) returns 1.02 (meaning 1 and 2/32).",
];

static ARGS_DPRODUCT: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column whose values to multiply", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DPRODUCT: &[&str] = &[
    "=DPRODUCT(A1:D20, \"Factor\", G1:G2) multiplies all factor values that match the conditions.",
];

static ARGS_DROP: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Source array", optional: false },
    FnArg { name: "rows", ty: "integer", desc: "Rows to drop from the top; negative drops from the bottom", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Columns to drop from the left; negative drops from the right", optional: false },
];
static EXAMPLES_DROP: &[&str] = &[
    "=DROP(A1:D10, 1) removes the first row; =DROP(A1:D10, -2) removes the last two rows.",
];

static ARGS_DSTDEV: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to measure, by header name or 1-based index", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DSTDEV: &[&str] = &[
    "=DSTDEV(A1:D100, \"Score\", F1:F2) estimates the variability of scores in the matched group.",
];

static ARGS_DSTDEVP: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to measure, treating matches as the whole population", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DSTDEVP: &[&str] = &[
    "=DSTDEVP(A1:D100, \"Score\", F1:F2).",
];

static ARGS_DSUM: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to sum, by header name or 1-based index", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DSUM: &[&str] = &[
    "=DSUM(A1:D100, \"Revenue\", F1:F2) sums all revenue rows where the criteria are met.",
];

static ARGS_DURATION: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "coupon", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_DURATION: &[&str] = &[
    "=DURATION(A2, B2, 0.05, 0.04, 2, 0) returns the duration in years of a semiannual bond.",
];

static ARGS_DVAR: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to measure, treating matches as a sample", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DVAR: &[&str] = &[
    "=DVAR(A1:D100, \"Score\", G1:G2).",
];

static ARGS_DVARP: &[FnArg] = &[
    FnArg { name: "database", ty: "range", desc: "Full table including its header row", optional: false },
    FnArg { name: "field", ty: "text_or_integer", desc: "Column to measure, treating matches as the whole population", optional: false },
    FnArg { name: "criteria", ty: "range", desc: "Criteria range with a header and a condition", optional: false },
];
static EXAMPLES_DVARP: &[&str] = &[
    "=DVARP(A1:D100, \"Score\", G1:G2).",
];

static ARGS_EDATE: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Starting date", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Months to offset; positive moves forward, negative moves back", optional: false },
];
static EXAMPLES_EDATE: &[&str] = &[
    "=EDATE(A2, 6) returns the date six months after the date in A2.",
];

static ARGS_EFFECT: &[FnArg] = &[
    FnArg { name: "nominal_rate", ty: "number", desc: "Annual nominal interest rate as a decimal", optional: false },
    FnArg { name: "npery", ty: "integer", desc: "Number of compounding periods per year", optional: false },
];
static EXAMPLES_EFFECT: &[&str] = &[
    "=EFFECT(0.05, 12) returns the effective rate with monthly compounding.",
];

static ARGS_ENCODEURL: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to percent-encode for use in a URL", optional: false },
];
static EXAMPLES_ENCODEURL: &[&str] = &[
    "=ENCODEURL(\"a b&c\") returns \"a%20b%26c\".",
];

static ARGS_EOMONTH: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Reference date", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Months to offset; 0 returns the last day of start_date's own month", optional: false },
];
static EXAMPLES_EOMONTH: &[&str] = &[
    "=EOMONTH(A2, 0) returns the last day of the month containing A2; =EOMONTH(A2, 1) returns the last day of the following month.",
];

static ARGS_ERF: &[FnArg] = &[
    FnArg { name: "lower_limit", ty: "number", desc: "The lower bound for integrating the error function", optional: false },
    FnArg { name: "upper_limit", ty: "number", desc: "The upper bound; if omitted, integrates between 0 and lower_limit", optional: true },
];
static EXAMPLES_ERF: &[&str] = &[
    "=ERF(1) returns approximately 0.8427.",
];

static ARGS_ERF_PRECISE: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value up to which to integrate the error function", optional: false },
];
static EXAMPLES_ERF_PRECISE: &[&str] = &[
    "=ERF.PRECISE(1) returns approximately 0.8427.",
];

static ARGS_ERFC: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The lower bound for integrating the complementary error function", optional: false },
];
static EXAMPLES_ERFC: &[&str] = &[
    "=ERFC(1) returns approximately 0.1573.",
];

static ARGS_ERFC_PRECISE: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The lower bound for integrating the complementary error function", optional: false },
];
static EXAMPLES_ERFC_PRECISE: &[&str] = &[
    "=ERFC.PRECISE(1) returns approximately 0.1573.",
];

static ARGS_ERROR_TYPE: &[FnArg] = &[
    FnArg { name: "error_val", ty: "any", desc: "The error value to identify; usually a reference to a cell that may contain an error", optional: false },
];
static EXAMPLES_ERROR_TYPE: &[&str] = &[
    "=ERROR.TYPE(A2) returns 2 if A2 contains #DIV/0!.",
];

static ARGS_EVEN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round up to the nearest even integer", optional: false },
];
static EXAMPLES_EVEN: &[&str] = &[
    "=EVEN(3) returns 4; =EVEN(-3) returns -4.",
];

static ARGS_EXACT: &[FnArg] = &[
    FnArg { name: "text1", ty: "text", desc: "First string (comparison is case-sensitive)", optional: false },
    FnArg { name: "text2", ty: "text", desc: "Second string to compare against", optional: false },
];
static EXAMPLES_EXACT: &[&str] = &[
    "=EXACT(\"Apple\", \"apple\") returns FALSE.",
];

static ARGS_EXP: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Exponent to raise the mathematical constant e to", optional: false },
];
static EXAMPLES_EXP: &[&str] = &[
    "=EXP(1) returns e; =EXP(LN(x)) returns x.",
];

static ARGS_EXPAND: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Source array to expand", optional: false },
    FnArg { name: "rows", ty: "integer", desc: "Target number of rows", optional: false },
    FnArg { name: "columns", ty: "integer", desc: "Target number of columns", optional: true },
    FnArg { name: "...", ty: "any", desc: "Value to fill the added cells with; defaults to #N/A", optional: false },
];
static EXAMPLES_EXPAND: &[&str] = &[
    "=EXPAND(A1:B3, 5, 3, 0) extends the range to 5 rows and 3 columns, padding with 0.",
];

static ARGS_EXPON_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Non-negative value to evaluate", optional: false },
    FnArg { name: "lambda", ty: "number", desc: "Rate parameter (must be positive)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution; FALSE for the probability density", optional: false },
];
static EXAMPLES_EXPON_DIST: &[&str] = &[
    "=EXPON.DIST(2, 0.5, TRUE) returns the cumulative probability.",
];

static ARGS_EXPONDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate (non-negative)", optional: false },
    FnArg { name: "lambda", ty: "number", desc: "Rate parameter (must be positive)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for cumulative distribution; FALSE for probability density", optional: false },
];
static EXAMPLES_EXPONDIST: &[&str] = &[
    "=EXPONDIST(0.2, 10, TRUE) is equivalent to =EXPON.DIST(0.2, 10, TRUE).",
];

static ARGS_F_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "deg_freedom1", ty: "integer", desc: "The numerator degrees of freedom", optional: false },
    FnArg { name: "deg_freedom2", ty: "integer", desc: "The denominator degrees of freedom", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability density function", optional: false },
];
static EXAMPLES_F_DIST: &[&str] = &[
    "=F.DIST(2.5, 5, 10, TRUE) returns the left-tail probability for an F-statistic of 2.5.",
];

static ARGS_F_DIST_RT: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value at which to evaluate the function", optional: false },
    FnArg { name: "deg_freedom1", ty: "integer", desc: "The numerator degrees of freedom", optional: false },
    FnArg { name: "deg_freedom2", ty: "integer", desc: "The denominator degrees of freedom", optional: false },
];
static EXAMPLES_F_DIST_RT: &[&str] = &[
    "=F.DIST.RT(2.5, 5, 10) returns the right-tail p-value.",
];

static ARGS_F_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Left-tail probability between 0 and 1 associated with the F cumulative distribution", optional: false },
    FnArg { name: "deg_freedom1", ty: "integer", desc: "The numerator degrees of freedom", optional: false },
    FnArg { name: "deg_freedom2", ty: "integer", desc: "The denominator degrees of freedom", optional: false },
];
static EXAMPLES_F_INV: &[&str] = &[
    "=F.INV(0.95, 5, 10) returns the 95th-percentile F-value.",
];

static ARGS_F_INV_RT: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Right-tail probability between 0 and 1 associated with the F cumulative distribution", optional: false },
    FnArg { name: "deg_freedom1", ty: "integer", desc: "The numerator degrees of freedom", optional: false },
    FnArg { name: "deg_freedom2", ty: "integer", desc: "The denominator degrees of freedom", optional: false },
];
static EXAMPLES_F_INV_RT: &[&str] = &[
    "=F.INV.RT(0.05, 5, 10) returns the critical value at the 5% level.",
];

static ARGS_F_TEST: &[FnArg] = &[
    FnArg { name: "array1", ty: "range", desc: "The first array or range of data", optional: false },
    FnArg { name: "array2", ty: "range", desc: "The second array or range of data", optional: false },
];
static EXAMPLES_F_TEST: &[&str] = &[
    "=F.TEST(A2:A20, B2:B20) returns the two-tailed p-value.",
];

static ARGS_FACT: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Non-negative integer whose factorial you want", optional: false },
];
static EXAMPLES_FACT: &[&str] = &[
    "=FACT(5) returns 120.",
];

static ARGS_FACTDOUBLE: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Value for which to compute the double factorial (n!!)", optional: false },
];
static EXAMPLES_FACTDOUBLE: &[&str] = &[
    "=FACTDOUBLE(7) returns 105 (7×5×3×1).",
];

static ARGS_FALSE: &[FnArg] = &[
];
static EXAMPLES_FALSE: &[&str] = &[
    "=VLOOKUP(A2, B:C, 2, FALSE) performs an exact lookup.",
];

static ARGS_FDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate (non-negative)", optional: false },
    FnArg { name: "degrees_freedom1", ty: "integer", desc: "Numerator degrees of freedom", optional: false },
    FnArg { name: "degrees_freedom2", ty: "integer", desc: "Denominator degrees of freedom", optional: false },
];
static EXAMPLES_FDIST: &[&str] = &[
    "=FDIST(3, 5, 10) is equivalent to =F.DIST.RT(3, 5, 10).",
];

static ARGS_FILTER: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to filter", optional: false },
    FnArg { name: "include", ty: "logical_array", desc: "Boolean array of the same height (or width) indicating which rows (or columns) to keep", optional: false },
    FnArg { name: "...", ty: "any", desc: "Value to return when every row is filtered out; omitting causes a #CALC! error", optional: false },
];
static EXAMPLES_FILTER: &[&str] = &[
    "=FILTER(A2:D100, C2:C100=\"West\") returns all rows where column C is \"West\".",
];

static ARGS_FIND: &[FnArg] = &[
    FnArg { name: "find_text", ty: "text", desc: "Substring to locate (case-sensitive, no wildcards)", optional: false },
    FnArg { name: "within_text", ty: "text", desc: "String to search inside", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based character position to start the search from", optional: false },
];
static EXAMPLES_FIND: &[&str] = &[
    "=FIND(\"@\", A2) returns the position of the \"@\" in an email address.",
];

static ARGS_FINDB: &[FnArg] = &[
    FnArg { name: "find_text", ty: "text", desc: "Substring to locate (case-sensitive, no wildcards)", optional: false },
    FnArg { name: "within_text", ty: "text", desc: "String to search inside", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based character position to start the search from; defaults to 1", optional: true },
];
static EXAMPLES_FINDB: &[&str] = &[
    "=FINDB(\"A\", A2) returns the position of \"A\".",
];

static ARGS_FINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Right-tail probability between 0 and 1", optional: false },
    FnArg { name: "degrees_freedom1", ty: "integer", desc: "Numerator degrees of freedom", optional: false },
    FnArg { name: "degrees_freedom2", ty: "integer", desc: "Denominator degrees of freedom", optional: false },
];
static EXAMPLES_FINV: &[&str] = &[
    "=FINV(0.05, 5, 10) is equivalent to =F.INV.RT(0.05, 5, 10).",
];

static ARGS_FISHER: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The value to transform; must be greater than -1 and less than 1", optional: false },
];
static EXAMPLES_FISHER: &[&str] = &[
    "=FISHER(0.8) returns approximately 1.099.",
];

static ARGS_FISHERINV: &[FnArg] = &[
    FnArg { name: "y", ty: "number", desc: "The value for which to perform the inverse of the transformation", optional: false },
];
static EXAMPLES_FISHERINV: &[&str] = &[
    "=FISHERINV(1.099) returns approximately 0.8.",
];

static ARGS_FIXED: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to format as text", optional: false },
    FnArg { name: "decimals", ty: "integer", desc: "Decimal places to show; defaults to 2", optional: true },
    FnArg { name: "no_commas", ty: "logical", desc: "TRUE to suppress the thousands separator", optional: false },
];
static EXAMPLES_FIXED: &[&str] = &[
    "=FIXED(1234567.89, 2) returns \"1,234,567.89\".",
];

static ARGS_FLOOR: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round down", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Multiple to round down to", optional: false },
];
static EXAMPLES_FLOOR: &[&str] = &[
    "=FLOOR(4.7, 0.5) returns 4.5.",
];

static ARGS_FLOOR_MATH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round down", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Rounding multiple; defaults to 1", optional: true },
    FnArg { name: "mode", ty: "integer", desc: "0 rounds negative numbers toward negative infinity; 1 rounds them toward zero", optional: true },
];
static EXAMPLES_FLOOR_MATH: &[&str] = &[
    "=FLOOR.MATH(-4.7, 1) returns -5 (away from zero by default).",
];

static ARGS_FLOOR_PRECISE: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round down", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Multiple to round down to; always rounds toward negative infinity", optional: true },
];
static EXAMPLES_FLOOR_PRECISE: &[&str] = &[
    "=FLOOR.PRECISE(-4.3, 1) returns -5.",
];

static ARGS_FORECAST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The data point whose value you want to predict", optional: false },
    FnArg { name: "known_ys", ty: "number_or_range", desc: "The dependent data series", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "The independent data series", optional: false },
];
static EXAMPLES_FORECAST: &[&str] = &[
    "=FORECAST(13, B2:B10, A2:A10) predicts the y-value at x=13.",
];

static ARGS_FORECAST_LINEAR: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "The data point whose value you want to predict", optional: false },
    FnArg { name: "known_ys", ty: "number_or_range", desc: "The dependent data series", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "The independent data series", optional: false },
];
static EXAMPLES_FORECAST_LINEAR: &[&str] = &[
    "=FORECAST.LINEAR(13, B2:B10, A2:A10) predicts the y-value at x=13.",
];

static ARGS_FORMULATEXT: &[FnArg] = &[
    FnArg { name: "reference", ty: "reference", desc: "Cell containing the formula you want to see as text", optional: false },
];
static EXAMPLES_FORMULATEXT: &[&str] = &[
    "=FORMULATEXT(B2) returns the text of whatever formula is in B2.",
];

static ARGS_FREQUENCY: &[FnArg] = &[
    FnArg { name: "data_array", ty: "range", desc: "Values to count into bins", optional: false },
    FnArg { name: "bins_array", ty: "range", desc: "Upper boundary of each bin; must be sorted ascending", optional: false },
];
static EXAMPLES_FREQUENCY: &[&str] = &[
    "=FREQUENCY(A2:A20, C2:C5) counts scores into bands defined by C2:C5.",
];

static ARGS_FTEST: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset", optional: false },
];
static EXAMPLES_FTEST: &[&str] = &[
    "=FTEST(A2:A10, B2:B10) is equivalent to =F.TEST(A2:A10, B2:B10).",
];

static ARGS_FV: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pmt", ty: "number", desc: "Fixed payment made each period", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value (lump sum at the start); defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_FV: &[&str] = &[
    "=FV(rate, nper, pmt) returns the total amount accumulated.",
];

static ARGS_FVSCHEDULE: &[FnArg] = &[
    FnArg { name: "principal", ty: "number", desc: "Starting value of the investment", optional: false },
    FnArg { name: "schedule", ty: "range", desc: "Array of interest rates to apply in successive periods", optional: false },
];
static EXAMPLES_FVSCHEDULE: &[&str] = &[
    "=FVSCHEDULE(1000, {0.05, 0.04, 0.06}) compounds 1000 over three years at different rates.",
];

static ARGS_GAMMA: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Positive real number (non-integer negatives are also accepted)", optional: false },
];
static EXAMPLES_GAMMA: &[&str] = &[
    "=GAMMA(5) returns 24 (= 4!).",
];

static ARGS_GAMMA_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Non-negative value to evaluate", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter (must be positive)", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter (must be positive)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution; FALSE for the probability density", optional: false },
];
static EXAMPLES_GAMMA_DIST: &[&str] = &[
    "=GAMMA.DIST(2, 2, 1, TRUE) returns the cumulative probability.",
];

static ARGS_GAMMA_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter of the gamma distribution", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter of the gamma distribution", optional: false },
];
static EXAMPLES_GAMMA_INV: &[&str] = &[
    "=GAMMA.INV(0.95, 2, 1) returns the 95th percentile.",
];

static ARGS_GAMMADIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Non-negative value to evaluate", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution; FALSE for the probability density", optional: false },
];
static EXAMPLES_GAMMADIST: &[&str] = &[
    "=GAMMADIST(2, 2, 1, TRUE) returns the cumulative probability.",
];

static ARGS_GAMMAINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter", optional: false },
];
static EXAMPLES_GAMMAINV: &[&str] = &[
    "=GAMMAINV(0.5, 9, 2) is equivalent to =GAMMA.INV(0.5, 9, 2).",
];

static ARGS_GAMMALN: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Positive real number", optional: false },
];
static EXAMPLES_GAMMALN: &[&str] = &[
    "=GAMMALN(10) returns ln(9!) ≈ 12.802.",
];

static ARGS_GAMMALN_PRECISE: &[FnArg] = &[
    FnArg { name: "...", ty: "number", desc: "Positive real number", optional: false },
];
static EXAMPLES_GAMMALN_PRECISE: &[&str] = &[
    "=GAMMALN.PRECISE(10).",
];

static ARGS_GAUSS: &[FnArg] = &[
    FnArg { name: "z", ty: "number", desc: "The number of standard deviations from the mean at which to evaluate the probability", optional: false },
];
static EXAMPLES_GAUSS: &[&str] = &[
    "=GAUSS(1) returns approximately 0.3413.",
];

static ARGS_GCD: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First non-negative integer", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Additional non-negative integers", optional: false },
];
static EXAMPLES_GCD: &[&str] = &[
    "=GCD(12, 8) returns 4.",
];

static ARGS_GEOMEAN: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First positive value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional positive values or ranges", optional: false },
];
static EXAMPLES_GEOMEAN: &[&str] = &[
    "=GEOMEAN(1.05, 1.08, 0.97) returns the average growth factor.",
];

static ARGS_GESTEP: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value to compare against the step threshold", optional: false },
    FnArg { name: "step", ty: "number", desc: "The cutoff to compare against; defaults to zero when omitted", optional: true },
];
static EXAMPLES_GESTEP: &[&str] = &[
    "=GESTEP(5, 3) returns 1; =GESTEP(2, 3) returns 0.",
];

static ARGS_GROWTH: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Known dependent values", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Known independent values; defaults to 1, 2, 3...", optional: true },
    FnArg { name: "new_xs", ty: "number_or_range", desc: "New x values for which to predict y", optional: true },
    FnArg { name: "const", ty: "logical", desc: "TRUE (default) fits the constant b; FALSE forces b=1", optional: true },
];
static EXAMPLES_GROWTH: &[&str] = &[
    "=GROWTH(B2:B6, A2:A6, A7:A10) predicts future values from an exponential curve.",
];

static ARGS_HARMEAN: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First positive value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional positive values or ranges", optional: false },
];
static EXAMPLES_HARMEAN: &[&str] = &[
    "=HARMEAN(A2:A10) returns the harmonic average.",
];

static ARGS_HEX2BIN: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Hexadecimal string to convert (up to 10 characters)", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_HEX2BIN: &[&str] = &[
    "=HEX2BIN(\"F\") returns \"1111\".",
];

static ARGS_HEX2DEC: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Hexadecimal string to convert", optional: false },
];
static EXAMPLES_HEX2DEC: &[&str] = &[
    "=HEX2DEC(\"FF\") returns 255.",
];

static ARGS_HEX2OCT: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Hexadecimal string to convert", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_HEX2OCT: &[&str] = &[
    "=HEX2OCT(\"F\") returns \"17\".",
];

static ARGS_HLOOKUP: &[FnArg] = &[
    FnArg { name: "lookup_value", ty: "any", desc: "Value to search for in the first row of the table", optional: false },
    FnArg { name: "table_array", ty: "range", desc: "Table to search, with the key row at the top", optional: false },
    FnArg { name: "row_index", ty: "integer", desc: "1-based row number within the table to return a value from", optional: false },
    FnArg { name: "range_lookup", ty: "logical", desc: "TRUE for approximate match (first row must be sorted); FALSE for exact match", optional: false },
];
static EXAMPLES_HLOOKUP: &[&str] = &[
    "=HLOOKUP(\"Q2\", A1:D5, 3, FALSE) finds \"Q2\" in row 1 and returns the value in row 3 of that column.",
];

static ARGS_HOUR: &[FnArg] = &[
    FnArg { name: "serial_number", ty: "date_or_time", desc: "Time or date-time value from which to extract the hour (0-23)", optional: false },
];
static EXAMPLES_HOUR: &[&str] = &[
    "=HOUR(A2) returns 14 if A2 contains 2:45 PM.",
];

static ARGS_HSTACK: &[FnArg] = &[
    FnArg { name: "array1", ty: "array", desc: "First array", optional: false },
    FnArg { name: "...", ty: "array", desc: "Additional arrays to append to the right", optional: false },
];
static EXAMPLES_HSTACK: &[&str] = &[
    "=HSTACK(A1:B10, D1:E10) joins two two-column ranges into a single four-column array.",
];

static ARGS_HYPERLINK: &[FnArg] = &[
    FnArg { name: "link_location", ty: "text", desc: "Target of the link: an URL (\"https://...\"), an email address (\"mailto:...\") or, with a \"#\" prefix, a location in this workbook (\"#Sheet1!A10\")", optional: false },
    FnArg { name: "friendly_name", ty: "any", desc: "Value displayed in the cell; if omitted, link_location is displayed", optional: true },
];
static EXAMPLES_HYPERLINK: &[&str] = &[
    "=HYPERLINK(\"https://www.ironcalc.com/\", \"IronCalc\") shows \"IronCalc\" linking to the IronCalc site.",
    "=HYPERLINK(\"#Sheet2!A10\", \"Jump\") shows \"Jump\" and selects A10 in Sheet2 when clicked.",
];

static ARGS_HYPGEOM_DIST: &[FnArg] = &[
    FnArg { name: "sample_s", ty: "integer", desc: "Count of successful draws in the sample", optional: false },
    FnArg { name: "number_sample", ty: "integer", desc: "How many items were drawn", optional: false },
    FnArg { name: "population_s", ty: "integer", desc: "Total successes available in the whole population", optional: false },
    FnArg { name: "number_pop", ty: "integer", desc: "Total size of the population", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability mass function", optional: false },
];
static EXAMPLES_HYPGEOM_DIST: &[&str] = &[
    "=HYPGEOM.DIST(3, 10, 20, 100, FALSE) returns the exact probability.",
];

static ARGS_HYPGEOMDIST: &[FnArg] = &[
    FnArg { name: "sample_s", ty: "integer", desc: "Successes in the sample", optional: false },
    FnArg { name: "number_sample", ty: "integer", desc: "Sample size", optional: false },
    FnArg { name: "population_s", ty: "integer", desc: "Successes in the population", optional: false },
    FnArg { name: "number_pop", ty: "integer", desc: "Population size", optional: false },
];
static EXAMPLES_HYPGEOMDIST: &[&str] = &[
    "=HYPGEOMDIST(1, 4, 8, 20) is equivalent to =HYPGEOM.DIST(1, 4, 8, 20, FALSE).",
];

static ARGS_IF: &[FnArg] = &[
    FnArg { name: "logical_test", ty: "logical", desc: "Condition to evaluate", optional: false },
    FnArg { name: "value_if_true", ty: "any", desc: "Value to return when the condition is TRUE", optional: false },
    FnArg { name: "value_if_false", ty: "any", desc: "Value to return when the condition is FALSE; returns FALSE if omitted", optional: true },
];
static EXAMPLES_IF: &[&str] = &[
    "=IF(A2>0, \"Positive\", \"Zero or negative\") labels each row based on its value.",
];

static ARGS_IFERROR: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to evaluate", optional: false },
    FnArg { name: "value_if_error", ty: "any", desc: "Value to return if the expression produces any error", optional: false },
];
static EXAMPLES_IFERROR: &[&str] = &[
    "=IFERROR(VLOOKUP(A2, B:C, 2, 0), \"Not found\").",
];

static ARGS_IFNA: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to evaluate", optional: false },
    FnArg { name: "value_if_na", ty: "any", desc: "Value to return specifically when the expression returns #N/A", optional: false },
];
static EXAMPLES_IFNA: &[&str] = &[
    "=IFNA(VLOOKUP(A2, B:C, 2, 0), \"Not found\") catches only #N/A.",
];

static ARGS_IFS: &[FnArg] = &[
    FnArg { name: "test1", ty: "logical", desc: "First condition to test", optional: false },
    FnArg { name: "value1", ty: "any", desc: "Value to return when test1 is TRUE", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional test/value pairs evaluated in order", optional: false },
];
static EXAMPLES_IFS: &[&str] = &[
    "=IFS(A2>=90, \"A\", A2>=80, \"B\", A2>=70, \"C\", TRUE, \"F\") assigns a letter grade.",
];

static ARGS_IMABS: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string, e.g. \"3+4i\"", optional: false },
];
static EXAMPLES_IMABS: &[&str] = &[
    "=IMABS(\"3+4i\") returns 5.",
];

static ARGS_IMAGINARY: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string; returns the imaginary coefficient", optional: false },
];
static EXAMPLES_IMAGINARY: &[&str] = &[
    "=IMAGINARY(\"3+4i\") returns 4.",
];

static ARGS_IMARGUMENT: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string; returns the angle in radians", optional: false },
];
static EXAMPLES_IMARGUMENT: &[&str] = &[
    "=IMARGUMENT(\"1+1i\") returns π/4 ≈ 0.785.",
];

static ARGS_IMCONJUGATE: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCONJUGATE: &[&str] = &[
    "=IMCONJUGATE(\"3+4i\") returns \"3-4i\".",
];

static ARGS_IMCOS: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCOS: &[&str] = &[
    "=IMCOS(\"1+1i\") returns a complex result.",
];

static ARGS_IMCOSH: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCOSH: &[&str] = &[
    "=IMCOSH(\"1+1i\").",
];

static ARGS_IMCOT: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCOT: &[&str] = &[
    "=IMCOT(\"1+1i\").",
];

static ARGS_IMCSC: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCSC: &[&str] = &[
    "=IMCSC(\"1+1i\").",
];

static ARGS_IMCSCH: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMCSCH: &[&str] = &[
    "=IMCSCH(\"1+1i\").",
];

static ARGS_IMDIV: &[FnArg] = &[
    FnArg { name: "complex_num1", ty: "complex", desc: "Dividend (complex number as text)", optional: false },
    FnArg { name: "complex_num2", ty: "complex", desc: "Divisor (complex number as text)", optional: false },
];
static EXAMPLES_IMDIV: &[&str] = &[
    "=IMDIV(\"3+4i\", \"1+2i\") returns the complex quotient.",
];

static ARGS_IMEXP: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMEXP: &[&str] = &[
    "=IMEXP(\"1+1i\") returns e^(1+i).",
];

static ARGS_IMLN: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMLN: &[&str] = &[
    "=IMLN(\"3+4i\") returns the complex natural logarithm.",
];

static ARGS_IMLOG10: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMLOG10: &[&str] = &[
    "=IMLOG10(\"3+4i\").",
];

static ARGS_IMLOG2: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMLOG2: &[&str] = &[
    "=IMLOG2(\"3+4i\").",
];

static ARGS_IMPOWER: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Base complex number as a text string", optional: false },
    FnArg { name: "number", ty: "number", desc: "Exponent to raise the complex number to", optional: false },
];
static EXAMPLES_IMPOWER: &[&str] = &[
    "=IMPOWER(\"1+1i\", 3) returns (1+i)³.",
];

static ARGS_IMPRODUCT: &[FnArg] = &[
    FnArg { name: "inumber1", ty: "complex", desc: "First complex number as a text string", optional: false },
    FnArg { name: "inumber2", ty: "complex", desc: "Additional complex numbers to multiply; at least one more required", optional: false },
];
static EXAMPLES_IMPRODUCT: &[&str] = &[
    "=IMPRODUCT(\"1+2i\", \"3+4i\") returns the complex product.",
];

static ARGS_IMREAL: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string; returns the real coefficient", optional: false },
];
static EXAMPLES_IMREAL: &[&str] = &[
    "=IMREAL(\"3+4i\") returns 3.",
];

static ARGS_IMSEC: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMSEC: &[&str] = &[
    "=IMSEC(\"1+1i\").",
];

static ARGS_IMSECH: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMSECH: &[&str] = &[
    "=IMSECH(\"1+1i\").",
];

static ARGS_IMSIN: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMSIN: &[&str] = &[
    "=IMSIN(\"1+1i\").",
];

static ARGS_IMSINH: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMSINH: &[&str] = &[
    "=IMSINH(\"1+1i\").",
];

static ARGS_IMSQRT: &[FnArg] = &[
    FnArg { name: "inumber", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMSQRT: &[&str] = &[
    "=IMSQRT(\"-1+0i\") returns \"0+1i\" (the imaginary unit).",
];

static ARGS_IMSUB: &[FnArg] = &[
    FnArg { name: "inumber1", ty: "complex", desc: "Minuend (complex number as text)", optional: false },
    FnArg { name: "inumber2", ty: "complex", desc: "Subtrahend (complex number as text)", optional: false },
];
static EXAMPLES_IMSUB: &[&str] = &[
    "=IMSUB(\"5+3i\", \"2+1i\") returns \"3+2i\".",
];

static ARGS_IMSUM: &[FnArg] = &[
    FnArg { name: "inumber1", ty: "complex", desc: "First complex number as a text string", optional: false },
    FnArg { name: "inumber2", ty: "complex", desc: "Additional complex numbers to add; at least one more required", optional: false },
];
static EXAMPLES_IMSUM: &[&str] = &[
    "=IMSUM(\"1+2i\", \"3+4i\") returns \"4+6i\".",
];

static ARGS_IMTAN: &[FnArg] = &[
    FnArg { name: "complex_num", ty: "complex", desc: "Complex number as a text string", optional: false },
];
static EXAMPLES_IMTAN: &[&str] = &[
    "=IMTAN(\"1+1i\").",
];

static ARGS_INDEX: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to retrieve from", optional: false },
    FnArg { name: "row_num", ty: "integer", desc: "1-based row to return; 0 returns the entire column", optional: false },
    FnArg { name: "col_num", ty: "integer", desc: "1-based column to return; 0 returns the entire row", optional: false },
    FnArg { name: "area_num", ty: "integer", desc: "Which area to use when the reference contains multiple separate areas", optional: true },
];
static EXAMPLES_INDEX: &[&str] = &[
    "=INDEX(B2:D10, MATCH(\"Alice\", A2:A10, 0), 2) returns Alice's value from the second column of the data.",
];

static ARGS_INDIRECT: &[FnArg] = &[
    FnArg { name: "ref_text", ty: "text", desc: "Cell address or range as a text string, e.g. \"B2\" or \"Sheet1!A1\"", optional: false },
    FnArg { name: "...", ty: "logical", desc: "TRUE or omitted for A1-style addresses; FALSE for R1C1-style", optional: false },
];
static EXAMPLES_INDIRECT: &[&str] = &[
    "=INDIRECT(\"Sheet2!A1\") returns whatever is in Sheet2's A1.",
];

static ARGS_INFO: &[FnArg] = &[
    FnArg { name: "type_text", ty: "text", desc: "Category of environment information to return, e.g. \"version\", \"osversion\", \"numfile\"", optional: false },
];
static EXAMPLES_INFO: &[&str] = &[
    "=INFO(\"version\") returns the Excel version string.",
];

static ARGS_INT: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round down to the nearest integer (toward negative infinity)", optional: false },
];
static EXAMPLES_INT: &[&str] = &[
    "=INT(4.9) returns 4.",
];

static ARGS_INTERCEPT: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent (y) data points", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent (x) data points, same count as known_ys", optional: false },
];
static EXAMPLES_INTERCEPT: &[&str] = &[
    "=INTERCEPT(B2:B20, A2:A20) returns the constant term of the best-fit line.",
];

static ARGS_INTRATE: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "investment", ty: "number", desc: "Amount invested", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Amount received at maturity", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_INTRATE: &[&str] = &[
    "=INTRATE(A2, B2, 1000, 1100, 0) returns the annual rate on a zero-coupon security.",
];

static ARGS_IPMT: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "per", ty: "integer", desc: "Period number to calculate the interest portion for (1-based)", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value of the loan", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Future value after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_IPMT: &[&str] = &[
    "=IPMT(rate, period, nper, pv) returns the interest amount for that one period.",
];

static ARGS_IRR: &[FnArg] = &[
    FnArg { name: "values", ty: "range", desc: "Cash flow amounts; negative values are outflows, positive are inflows", optional: false },
    FnArg { name: "...", ty: "number", desc: "Initial guess for the rate; defaults to 0.1", optional: false },
];
static EXAMPLES_IRR: &[&str] = &[
    "=IRR(A2:A10) returns the annualized rate of return for the cash-flow series.",
];

static ARGS_ISBLANK: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression or cell reference to test for emptiness", optional: false },
];
static EXAMPLES_ISBLANK: &[&str] = &[
    "=ISBLANK(A2) returns TRUE only if A2 has no content at all.",
];

static ARGS_ISERR: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test; returns TRUE for any error except #N/A", optional: false },
];
static EXAMPLES_ISERR: &[&str] = &[
    "=ISERR(A2) returns TRUE for #DIV/0!, #VALUE!, and #REF!, but not for #N/A.",
];

static ARGS_ISERROR: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test; returns TRUE for any error value", optional: false },
];
static EXAMPLES_ISERROR: &[&str] = &[
    "=IF(ISERROR(VLOOKUP(...)), \"Not found\", VLOOKUP(...)).",
];

static ARGS_ISEVEN: &[FnArg] = &[
    FnArg { name: "value", ty: "number", desc: "Number to test for being even", optional: false },
];
static EXAMPLES_ISEVEN: &[&str] = &[
    "=ISEVEN(4) returns TRUE; =ISEVEN(3) returns FALSE.",
];

static ARGS_ISFORMULA: &[FnArg] = &[
    FnArg { name: "reference", ty: "reference", desc: "Cell to check for containing a formula", optional: false },
];
static EXAMPLES_ISFORMULA: &[&str] = &[
    "=ISFORMULA(A2) returns TRUE if A2 has a formula.",
];

static ARGS_ISLOGICAL: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test for being a logical value (TRUE or FALSE)", optional: false },
];
static EXAMPLES_ISLOGICAL: &[&str] = &[
    "=ISLOGICAL(TRUE) returns TRUE; =ISLOGICAL(1) returns FALSE.",
];

static ARGS_ISNA: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test for the #N/A error specifically", optional: false },
];
static EXAMPLES_ISNA: &[&str] = &[
    "=IF(ISNA(VLOOKUP(...)), \"Not found\", VLOOKUP(...)).",
];

static ARGS_ISNONTEXT: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test; returns TRUE for anything that is not a text string", optional: false },
];
static EXAMPLES_ISNONTEXT: &[&str] = &[
    "=ISNONTEXT(42) returns TRUE; =ISNONTEXT(\"hello\") returns FALSE.",
];

static ARGS_ISNUMBER: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test for being a numeric value", optional: false },
];
static EXAMPLES_ISNUMBER: &[&str] = &[
    "=ISNUMBER(A2) returns TRUE if A2 holds a numeric value.",
];

static ARGS_ISO_CEILING: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "The value you want to round up", optional: false },
    FnArg { name: "significance", ty: "number", desc: "The multiple to round up to; defaults to 1 when omitted", optional: true },
];
static EXAMPLES_ISO_CEILING: &[&str] = &[
    "=ISO.CEILING(4.3, 0.5) returns 4.5.",
];

static ARGS_ISODD: &[FnArg] = &[
    FnArg { name: "value", ty: "number", desc: "Number to test for being odd", optional: false },
];
static EXAMPLES_ISODD: &[&str] = &[
    "=ISODD(3) returns TRUE; =ISODD(4) returns FALSE.",
];

static ARGS_ISOMITTED: &[FnArg] = &[
    FnArg { name: "argument", ty: "any", desc: "A LAMBDA parameter to test for having been omitted by the caller", optional: false },
];
static EXAMPLES_ISOMITTED: &[&str] = &[
    "inside a LAMBDA, =IF(ISOMITTED(x), 0, x) defaults x to 0 when not provided.",
];

static ARGS_ISOWEEKNUM: &[FnArg] = &[
    FnArg { name: "date", ty: "date", desc: "Date whose ISO week number (1-53, Monday-based) you want", optional: false },
];
static EXAMPLES_ISOWEEKNUM: &[&str] = &[
    "=ISOWEEKNUM(DATE(2025,1,1)) returns 1.",
];

static ARGS_ISPMT: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "per", ty: "integer", desc: "Period number to calculate interest for (0-based)", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value of the investment", optional: false },
];
static EXAMPLES_ISPMT: &[&str] = &[
    "=ISPMT(rate, period, nper, pv).",
];

static ARGS_ISREF: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test for being a cell or range reference", optional: false },
];
static EXAMPLES_ISREF: &[&str] = &[
    "=ISREF(INDIRECT(A2)) returns TRUE if A2 holds a valid cell address.",
];

static ARGS_ISTEXT: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test for being a text string", optional: false },
];
static EXAMPLES_ISTEXT: &[&str] = &[
    "=ISTEXT(\"hello\") returns TRUE; =ISTEXT(42) returns FALSE.",
];

static ARGS_KURT: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_KURT: &[&str] = &[
    "=KURT(A2:A100) returns the excess kurtosis.",
];

static ARGS_LAMBDA: &[FnArg] = &[
    FnArg { name: "parameter", ty: "any", desc: "A name for a value passed to the function, e.g. x. Optional; add one per parameter (up to 253).", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional parameter names.", optional: false },
    FnArg { name: "calculation", ty: "any", desc: "The formula to evaluate using the parameters. Always the last argument.", optional: false },
];
static EXAMPLES_LAMBDA: &[&str] = &[
    "=LAMBDA(x, x^2)(5) returns 25 inline; stored as SQUARE, you can use =SQUARE(5) anywhere.",
];

static ARGS_LARGE: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Values to search", optional: false },
    FnArg { name: "k", ty: "integer", desc: "Rank from the top (1 returns the maximum)", optional: false },
];
static EXAMPLES_LARGE: &[&str] = &[
    "=LARGE(A2:A100, 3) returns the third-largest value.",
];

static ARGS_LCM: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First positive integer", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Additional positive integers", optional: false },
];
static EXAMPLES_LCM: &[&str] = &[
    "=LCM(4, 6) returns 12.",
];

static ARGS_LEFT: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "Number of characters to extract from the start", optional: false },
];
static EXAMPLES_LEFT: &[&str] = &[
    "=LEFT(A2, 3) returns the first 3 characters of A2.",
];

static ARGS_LEFTB: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "How many characters to take from the start; defaults to 1 when omitted", optional: true },
];
static EXAMPLES_LEFTB: &[&str] = &[
    "=LEFTB(A2, 4) returns the leftmost 4 characters.",
];

static ARGS_LEN: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String whose character count you want", optional: false },
];
static EXAMPLES_LEN: &[&str] = &[
    "=LEN(A2) returns the character count.",
];

static ARGS_LENB: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String whose character count you want", optional: false },
];
static EXAMPLES_LENB: &[&str] = &[
    "=LENB(A2) returns the character count.",
];

static ARGS_LET: &[FnArg] = &[
    FnArg { name: "name1", ty: "text", desc: "Name of the first variable", optional: false },
    FnArg { name: "value1", ty: "any", desc: "Value or expression to assign to name1", optional: false },
    FnArg { name: "name2/value2", ty: "any", desc: "Additional name/value pairs (always in pairs)", optional: false },
    FnArg { name: "...", ty: "any", desc: "The final argument is the formula that uses the defined names", optional: false },
];
static EXAMPLES_LET: &[&str] = &[
    "=LET(rate, 0.2, gross, A2*1.15, gross*(1-rate)) computes the net amount.",
];

static ARGS_LINEST: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent data series", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent data series; defaults to 1, 2, 3...", optional: true },
    FnArg { name: "const", ty: "logical", desc: "TRUE includes the intercept; FALSE forces it to zero", optional: true },
    FnArg { name: "stats", ty: "logical", desc: "TRUE returns additional regression statistics; FALSE returns just the coefficients", optional: true },
];
static EXAMPLES_LINEST: &[&str] = &[
    "=LINEST(C2:C10, A2:B10, TRUE, TRUE) returns full regression statistics for two predictors.",
];

static ARGS_LN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Positive real number whose natural logarithm you want", optional: false },
];
static EXAMPLES_LN: &[&str] = &[
    "=LN(EXP(1)) returns 1; =LN(100) ≈ 4.605.",
];

static ARGS_LOG: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Positive real number", optional: false },
    FnArg { name: "...", ty: "number", desc: "Logarithm base; defaults to 10", optional: false },
];
static EXAMPLES_LOG: &[&str] = &[
    "=LOG(1000, 10) returns 3; =LOG(8, 2) returns 3.",
];

static ARGS_LOG10: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Positive real number whose base-10 logarithm you want", optional: false },
];
static EXAMPLES_LOG10: &[&str] = &[
    "=LOG10(1000) returns 3.",
];

static ARGS_LOGEST: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent data series (must be positive)", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent data series; defaults to 1, 2, 3...", optional: true },
    FnArg { name: "const", ty: "logical", desc: "TRUE includes the base constant; FALSE forces it to 1", optional: true },
    FnArg { name: "stats", ty: "logical", desc: "TRUE returns additional regression statistics", optional: true },
];
static EXAMPLES_LOGEST: &[&str] = &[
    "=LOGEST(B2:B10, A2:A10, TRUE, FALSE) returns the base and multiplier of the best-fit exponential curve.",
];

static ARGS_LOGINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Mean of the underlying normal distribution (ln x)", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation of the underlying normal distribution", optional: false },
];
static EXAMPLES_LOGINV: &[&str] = &[
    "=LOGINV(0.5, 3, 1) is equivalent to =LOGNORM.INV(0.5, 3, 1).",
];

static ARGS_LOGNORM_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Point at which to evaluate the distribution; must be positive", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Mean of the variable's natural logarithm", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation of the variable's natural logarithm", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability density function", optional: false },
];
static EXAMPLES_LOGNORM_DIST: &[&str] = &[
    "=LOGNORM.DIST(4, 1, 0.5, TRUE) returns the cumulative probability.",
];

static ARGS_LOGNORM_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Cumulative probability between 0 and 1 for the log-normal distribution", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Mean of the variable's natural logarithm", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation of the variable's natural logarithm", optional: false },
];
static EXAMPLES_LOGNORM_INV: &[&str] = &[
    "=LOGNORM.INV(0.9, 1, 0.5) returns the 90th percentile.",
];

static ARGS_LOGNORMDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate (must be positive)", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Mean of the underlying normal distribution (ln x)", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation of the underlying normal distribution", optional: false },
];
static EXAMPLES_LOGNORMDIST: &[&str] = &[
    "=LOGNORMDIST(4, 3, 1) is equivalent to =LOGNORM.DIST(4, 3, 1, TRUE).",
];

static ARGS_LOOKUP: &[FnArg] = &[
    FnArg { name: "lookup_value", ty: "any", desc: "Value to search for", optional: false },
    FnArg { name: "lookup_vector", ty: "range", desc: "Sorted single-row or single-column range to search in", optional: true },
    FnArg { name: "...", ty: "range", desc: "Range to return a value from; defaults to lookup_vector", optional: false },
];
static EXAMPLES_LOOKUP: &[&str] = &[
    "=LOOKUP(B2, rate_column, bracket_column) returns the bracket corresponding to B2.",
];

static ARGS_LOWER: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to convert to lowercase", optional: false },
];
static EXAMPLES_LOWER: &[&str] = &[
    "=LOWER(\"HELLO WORLD\") returns \"hello world\".",
];

static ARGS_MAKEARRAY: &[FnArg] = &[
    FnArg { name: "rows", ty: "integer", desc: "Number of rows in the output array", optional: false },
    FnArg { name: "cols", ty: "integer", desc: "Number of columns in the output array", optional: false },
    FnArg { name: "lambda", ty: "function", desc: "LAMBDA(row, col) called for each cell to produce its value", optional: false },
];
static EXAMPLES_MAKEARRAY: &[&str] = &[
    "=MAKEARRAY(3, 4, LAMBDA(r, c, r*c)) builds a 3×4 multiplication table.",
];

static ARGS_MAP: &[FnArg] = &[
    FnArg { name: "array1", ty: "array", desc: "First array to pass element-wise to the LAMBDA", optional: false },
    FnArg { name: "array2", ty: "array", desc: "Second array (additional arrays may follow before the LAMBDA)", optional: false },
    FnArg { name: "...", ty: "function", desc: "LAMBDA that receives one element from each array and returns a value; must be the last argument", optional: false },
];
static EXAMPLES_MAP: &[&str] = &[
    "=MAP(A2:A10, LAMBDA(x, x^2)) returns the squares of each value.",
];

static ARGS_MATCH: &[FnArg] = &[
    FnArg { name: "lookup_value", ty: "any", desc: "Value to find", optional: false },
    FnArg { name: "lookup_array", ty: "range", desc: "Single-row or single-column range to search", optional: false },
    FnArg { name: "match_type", ty: "integer", desc: "-1 finds the smallest value >= lookup_value (descending order required); 0 finds the first exact match; 1 finds the largest value <= lookup_value (ascending order required)", optional: false },
];
static EXAMPLES_MATCH: &[&str] = &[
    "=MATCH(\"Alice\", A2:A100, 0) returns the row number of \"Alice\" in the range.",
];

static ARGS_MAX: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MAX: &[&str] = &[
    "=MAX(A2:A100) returns the largest value in the range.",
];

static ARGS_MAXA: &[FnArg] = &[
    FnArg { name: "value1", ty: "any", desc: "First value or range; text counts as 0, TRUE as 1, FALSE as 0", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MAXA: &[&str] = &[
    "=MAXA(A2:A20) returns the maximum even if the range contains text.",
];

static ARGS_MAXIFS: &[FnArg] = &[
    FnArg { name: "max_range", ty: "range", desc: "Cells to find the maximum in", optional: false },
    FnArg { name: "range1", ty: "range", desc: "First criteria range", optional: true },
    FnArg { name: "criteria1", ty: "any", desc: "Condition for range1", optional: true },
    FnArg { name: "range2", ty: "range", desc: "Additional criteria range", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional criteria for the extra ranges", optional: false },
];
static EXAMPLES_MAXIFS: &[&str] = &[
    "=MAXIFS(C2:C100, B2:B100, \"West\") returns the largest value in C where B is \"West\".",
];

static ARGS_MDETERM: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Square numeric matrix (same number of rows and columns)", optional: false },
];
static EXAMPLES_MDETERM: &[&str] = &[
    "=MDETERM(A1:D4) returns the determinant of the 4×4 matrix.",
];

static ARGS_MDURATION: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "coupon", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_MDURATION: &[&str] = &[
    "=MDURATION(A2, B2, 0.05, 0.04, 2, 0) returns the modified duration of a semiannual bond.",
];

static ARGS_MEDIAN: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MEDIAN: &[&str] = &[
    "=MEDIAN(A2:A100) returns the midpoint value.",
];

static ARGS_MID: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based position of the first character to extract", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "Number of characters to extract", optional: false },
];
static EXAMPLES_MID: &[&str] = &[
    "=MID(A2, 5, 3) returns 3 characters starting at position 5.",
];

static ARGS_MIDB: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based character position where the extraction begins", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "How many characters to pull from that position", optional: false },
];
static EXAMPLES_MIDB: &[&str] = &[
    "=MIDB(A2, 3, 4) returns 4 characters starting at position 3.",
];

static ARGS_MIN: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MIN: &[&str] = &[
    "=MIN(A2:A100) returns the smallest value.",
];

static ARGS_MINA: &[FnArg] = &[
    FnArg { name: "value1", ty: "any", desc: "First value or range; text counts as 0, TRUE as 1, FALSE as 0", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MINA: &[&str] = &[
    "=MINA(A2:A20) returns the minimum including any text (as 0) or FALSE values.",
];

static ARGS_MINIFS: &[FnArg] = &[
    FnArg { name: "min_range", ty: "range", desc: "Cells to find the minimum in", optional: false },
    FnArg { name: "range1", ty: "range", desc: "First criteria range", optional: true },
    FnArg { name: "criteria1", ty: "any", desc: "Condition for range1", optional: true },
    FnArg { name: "range2", ty: "range", desc: "Additional criteria range", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional criteria for the extra ranges", optional: false },
];
static EXAMPLES_MINIFS: &[&str] = &[
    "=MINIFS(C2:C100, B2:B100, \"West\") returns the smallest value in C where B is \"West\".",
];

static ARGS_MINUTE: &[FnArg] = &[
    FnArg { name: "serial_number", ty: "date_or_time", desc: "Time or date-time value from which to extract the minute (0-59)", optional: false },
];
static EXAMPLES_MINUTE: &[&str] = &[
    "=MINUTE(A2) returns 30 if A2 contains 9:30 AM.",
];

static ARGS_MINVERSE: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Square invertible numeric matrix", optional: false },
];
static EXAMPLES_MINVERSE: &[&str] = &[
    "=MINVERSE(A1:B2) returns the 2×2 inverse.",
];

static ARGS_MIRR: &[FnArg] = &[
    FnArg { name: "values", ty: "range", desc: "Cash flow amounts; negative values are outflows, positive are inflows", optional: false },
    FnArg { name: "finance_rate", ty: "number", desc: "Cost of capital applied to the cash outflows", optional: false },
    FnArg { name: "reinvest_rate", ty: "number", desc: "Rate of return assumed for reinvested positive cash flows", optional: false },
];
static EXAMPLES_MIRR: &[&str] = &[
    "=MIRR(values, finance_rate, reinvest_rate).",
];

static ARGS_MMULT: &[FnArg] = &[
    FnArg { name: "array1", ty: "array", desc: "First matrix, with m rows and n columns", optional: false },
    FnArg { name: "array2", ty: "array", desc: "Second matrix, with n rows and p columns", optional: false },
];
static EXAMPLES_MMULT: &[&str] = &[
    "=MMULT(A1:B2, D1:E2) multiplies the two 2×2 matrices.",
];

static ARGS_MOD: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Dividend", optional: false },
    FnArg { name: "divisor", ty: "number", desc: "Divisor; the result carries the same sign as the divisor", optional: false },
];
static EXAMPLES_MOD: &[&str] = &[
    "=MOD(10, 3) returns 1.",
];

static ARGS_MODE: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MODE: &[&str] = &[
    "=MODE(A2:A20) is equivalent to =MODE.SNGL(A2:A20).",
];

static ARGS_MODE_MULT: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MODE_MULT: &[&str] = &[
    "=MODE.MULT(A2:A20) returns an array of all tied-most-frequent values.",
];

static ARGS_MODE_SNGL: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_MODE_SNGL: &[&str] = &[
    "=MODE.SNGL(A2:A20) returns the value that appears most often.",
];

static ARGS_MONTH: &[FnArg] = &[
    FnArg { name: "date", ty: "date", desc: "Date value from which to extract the month number (1-12)", optional: false },
];
static EXAMPLES_MONTH: &[&str] = &[
    "=MONTH(A2) returns 3 for any date in March.",
];

static ARGS_MROUND: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round", optional: false },
    FnArg { name: "significance", ty: "number", desc: "Multiple to round to; must have the same sign as number", optional: false },
];
static EXAMPLES_MROUND: &[&str] = &[
    "=MROUND(37, 5) returns 35; =MROUND(38, 5) returns 40.",
];

static ARGS_MULTINOMIAL: &[FnArg] = &[
    FnArg { name: "number1", ty: "integer", desc: "First non-negative integer", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Additional non-negative integers", optional: false },
];
static EXAMPLES_MULTINOMIAL: &[&str] = &[
    "=MULTINOMIAL(2, 3, 4) returns 9!/(2!×3!×4!) = 1260.",
];

static ARGS_MUNIT: &[FnArg] = &[
    FnArg { name: "dimension", ty: "integer", desc: "Size of the square identity matrix to generate (n × n)", optional: false },
];
static EXAMPLES_MUNIT: &[&str] = &[
    "=MUNIT(3) returns a 3×3 identity matrix.",
];

static ARGS_N: &[FnArg] = &[
    FnArg { name: "...", ty: "any", desc: "Value to convert: numbers pass through, TRUE becomes 1, dates become their serial number, everything else becomes 0", optional: false },
];
static EXAMPLES_N: &[&str] = &[
    "=N(TRUE) returns 1; =N(\"hello\") returns 0.",
];

static ARGS_NA: &[FnArg] = &[
];
static EXAMPLES_NA: &[&str] = &[
    "=IF(A2=\"\", NA(), A2) inserts #N/A wherever A2 is blank.",
];

static ARGS_NEGBINOM_DIST: &[FnArg] = &[
    FnArg { name: "number_f", ty: "integer", desc: "How many failures occur before the successes are reached", optional: false },
    FnArg { name: "number_s", ty: "integer", desc: "The target number of successes to stop at", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Chance of success on each individual trial", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability mass function", optional: false },
];
static EXAMPLES_NEGBINOM_DIST: &[&str] = &[
    "=NEGBINOM.DIST(5, 3, 0.5, FALSE) returns the probability of 5 failures before the 3rd success.",
];

static ARGS_NEGBINOMDIST: &[FnArg] = &[
    FnArg { name: "number_f", ty: "integer", desc: "Number of failures", optional: false },
    FnArg { name: "number_s", ty: "integer", desc: "Threshold number of successes", optional: false },
    FnArg { name: "probability_s", ty: "number", desc: "Probability of success on each trial", optional: false },
];
static EXAMPLES_NEGBINOMDIST: &[&str] = &[
    "=NEGBINOMDIST(10, 5, 0.25) is equivalent to =NEGBINOM.DIST(10, 5, 0.25, FALSE).",
];

static ARGS_NETWORKDAYS: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "First day of the period", optional: false },
    FnArg { name: "end_date", ty: "date", desc: "Last day of the period", optional: false },
    FnArg { name: "holidays", ty: "range", desc: "Optional list of dates to exclude as non-working days", optional: true },
];
static EXAMPLES_NETWORKDAYS: &[&str] = &[
    "=NETWORKDAYS(A2, B2, Holidays) returns the count of business days, skipping dates listed in the Holidays range.",
];

static ARGS_NETWORKDAYS_INTL: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "First day of the period", optional: false },
    FnArg { name: "end_date", ty: "date", desc: "Last day of the period", optional: false },
    FnArg { name: "weekend", ty: "any", desc: "Weekend number code or 7-character day mask; defaults to Saturday and Sunday", optional: true },
    FnArg { name: "holidays", ty: "range", desc: "Optional list of dates to exclude as non-working days", optional: true },
];
static EXAMPLES_NETWORKDAYS_INTL: &[&str] = &[
    "=NETWORKDAYS.INTL(A2, B2, 7, Holidays) treats Friday and Saturday as the weekend.",
];

static ARGS_NOMINAL: &[FnArg] = &[
    FnArg { name: "effect_rate", ty: "number", desc: "Effective annual interest rate as a decimal", optional: false },
    FnArg { name: "npery", ty: "integer", desc: "Number of compounding periods per year", optional: false },
];
static EXAMPLES_NOMINAL: &[&str] = &[
    "=NOMINAL(0.0512, 12) returns the nominal rate with monthly compounding.",
];

static ARGS_NORM_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Arithmetic mean of the distribution", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation (must be positive)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability density", optional: false },
];
static EXAMPLES_NORM_DIST: &[&str] = &[
    "=NORM.DIST(75, 70, 10, TRUE) returns P(X ≤ 75) for a N(70, 10) distribution.",
];

static ARGS_NORM_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Arithmetic mean of the distribution", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation (must be positive)", optional: false },
];
static EXAMPLES_NORM_INV: &[&str] = &[
    "=NORM.INV(0.95, 70, 10) returns the 95th percentile of a N(70, 10) distribution.",
];

static ARGS_NORM_S_DIST: &[FnArg] = &[
    FnArg { name: "z", ty: "number", desc: "Standard normal z-score to evaluate", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution; FALSE for the probability density", optional: false },
];
static EXAMPLES_NORM_S_DIST: &[&str] = &[
    "=NORM.S.DIST(1.96, TRUE) returns approximately 0.975.",
];

static ARGS_NORM_S_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
];
static EXAMPLES_NORM_S_INV: &[&str] = &[
    "=NORM.S.INV(0.975) returns approximately 1.96.",
];

static ARGS_NORMDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Arithmetic mean of the distribution", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for cumulative distribution; FALSE for probability density", optional: false },
];
static EXAMPLES_NORMDIST: &[&str] = &[
    "=NORMDIST(42, 40, 1.5, TRUE) is equivalent to =NORM.DIST(42, 40, 1.5, TRUE).",
];

static ARGS_NORMINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Arithmetic mean", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation", optional: false },
];
static EXAMPLES_NORMINV: &[&str] = &[
    "=NORMINV(0.9, 0, 1) is equivalent to =NORM.INV(0.9, 0, 1).",
];

static ARGS_NORMSDIST: &[FnArg] = &[
    FnArg { name: "z", ty: "number", desc: "Standard normal z-score", optional: false },
];
static EXAMPLES_NORMSDIST: &[&str] = &[
    "=NORMSDIST(1.96) is equivalent to =NORM.S.DIST(1.96, TRUE).",
];

static ARGS_NORMSINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Probability between 0 and 1 exclusive", optional: false },
];
static EXAMPLES_NORMSINV: &[&str] = &[
    "=NORMSINV(0.975) is equivalent to =NORM.S.INV(0.975).",
];

static ARGS_NOT: &[FnArg] = &[
    FnArg { name: "logical", ty: "logical", desc: "Value or expression to negate", optional: false },
];
static EXAMPLES_NOT: &[&str] = &[
    "=NOT(ISBLANK(A2)) returns TRUE when A2 has content.",
];

static ARGS_NOW: &[FnArg] = &[
    FnArg { name: "timezone", ty: "text", desc: "Optional IANA timezone name to return the current time in that zone instead of the local time", optional: true },
];
static EXAMPLES_NOW: &[&str] = &[
    "=NOW()-A2 shows how many days (and fraction of a day) have passed since the date in A2.",
];

static ARGS_NPER: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "pmt", ty: "number", desc: "Fixed payment per period", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Desired future value after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_NPER: &[&str] = &[
    "=NPER(rate, pmt, pv) returns the number of payment periods.",
];

static ARGS_NPV: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Discount rate per period", optional: false },
    FnArg { name: "value1", ty: "number_or_range", desc: "First future cash flow", optional: true },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional cash flows in chronological order", optional: false },
];
static EXAMPLES_NPV: &[&str] = &[
    "=NPV(rate, value1, value2, ...) + initial_investment.",
];

static ARGS_NUMBERVALUE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Number represented as a text string", optional: false },
    FnArg { name: "decimal_separator", ty: "text", desc: "Character used as the decimal point; defaults to the locale setting", optional: true },
    FnArg { name: "...", ty: "text", desc: "Character used as the thousands separator", optional: false },
];
static EXAMPLES_NUMBERVALUE: &[&str] = &[
    "=NUMBERVALUE(\"1.234,56\", \",\", \".\") returns 1234.56.",
];

static ARGS_OCT2BIN: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Octal string to convert (up to 10 digits)", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_OCT2BIN: &[&str] = &[
    "=OCT2BIN(\"7\") returns \"111\".",
];

static ARGS_OCT2DEC: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Octal string to convert to decimal", optional: false },
];
static EXAMPLES_OCT2DEC: &[&str] = &[
    "=OCT2DEC(\"17\") returns 15.",
];

static ARGS_OCT2HEX: &[FnArg] = &[
    FnArg { name: "number", ty: "text", desc: "Octal string to convert", optional: false },
    FnArg { name: "places", ty: "integer", desc: "Minimum width of the result, padded with leading zeros", optional: true },
];
static EXAMPLES_OCT2HEX: &[&str] = &[
    "=OCT2HEX(\"77\") returns \"3F\".",
];

static ARGS_ODD: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round up to the nearest odd integer away from zero", optional: false },
];
static EXAMPLES_ODD: &[&str] = &[
    "=ODD(4) returns 5; =ODD(-4) returns -5.",
];

static ARGS_ODDFPRICE: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "issue", ty: "date", desc: "Issue date of the security", optional: false },
    FnArg { name: "first_coupon", ty: "date", desc: "First coupon date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_ODDFPRICE: &[&str] = &[
    "=ODDFPRICE(A2, B2, C2, D2, 0.05, 0.04, 100, 2, 0) prices a bond with a short first coupon.",
];

static ARGS_ODDFYIELD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "issue", ty: "date", desc: "Issue date of the security", optional: false },
    FnArg { name: "first_coupon", ty: "date", desc: "First coupon date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_ODDFYIELD: &[&str] = &[
    "=ODDFYIELD(A2, B2, C2, D2, 0.05, 98, 100, 2, 0) returns the yield of a bond with a short first coupon bought below par.",
];

static ARGS_ODDLPRICE: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "last_interest", ty: "date", desc: "Last coupon date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_ODDLPRICE: &[&str] = &[
    "=ODDLPRICE(A2, B2, C2, 0.05, 0.04, 100, 2, 0) prices a bond with an irregular final coupon.",
];

static ARGS_ODDLYIELD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "last_interest", ty: "date", desc: "Last coupon date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_ODDLYIELD: &[&str] = &[
    "=ODDLYIELD(A2, B2, C2, 0.05, 98, 100, 2, 0) returns the yield of a bond with an irregular final coupon bought below par.",
];

static ARGS_OFFSET: &[FnArg] = &[
    FnArg { name: "reference", ty: "reference", desc: "Starting cell or range", optional: false },
    FnArg { name: "rows", ty: "integer", desc: "Rows to move down; negative moves up", optional: true },
    FnArg { name: "cols", ty: "integer", desc: "Columns to move right; negative moves left", optional: true },
    FnArg { name: "height", ty: "integer", desc: "Height of the returned range in rows; defaults to the height of reference", optional: true },
    FnArg { name: "...", ty: "integer", desc: "Width of the returned range in columns; defaults to the width of reference", optional: false },
];
static EXAMPLES_OFFSET: &[&str] = &[
    "=SUM(OFFSET(A1, 0, 0, 12, 1)) sums a 12-row column starting at A1.",
];

static ARGS_OR: &[FnArg] = &[
    FnArg { name: "logical1", ty: "logical", desc: "First condition to test", optional: false },
    FnArg { name: "...", ty: "logical", desc: "Additional conditions; returns TRUE if any is TRUE", optional: false },
];
static EXAMPLES_OR: &[&str] = &[
    "=OR(A2=\"East\", A2=\"West\") returns TRUE for either region.",
];

static ARGS_PDURATION: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Current (present) value", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Target future value", optional: false },
];
static EXAMPLES_PDURATION: &[&str] = &[
    "=PDURATION(rate, pv, fv) returns the number of periods needed.",
];

static ARGS_PEARSON: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset, same size as array1", optional: false },
];
static EXAMPLES_PEARSON: &[&str] = &[
    "=PEARSON(A2:A50, B2:B50) returns the correlation coefficient.",
];

static ARGS_PERCENTILE: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "k", ty: "number", desc: "Percentile between 0 and 1 inclusive", optional: false },
];
static EXAMPLES_PERCENTILE: &[&str] = &[
    "=PERCENTILE(A2:A20, 0.9) is equivalent to =PERCENTILE.INC(A2:A20, 0.9).",
];

static ARGS_PERCENTILE_EXC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "k", ty: "number", desc: "Percentile between 0 and 1 exclusive", optional: false },
];
static EXAMPLES_PERCENTILE_EXC: &[&str] = &[
    "=PERCENTILE.EXC(A2:A20, 0.9) returns the 90th percentile, excluding extremes.",
];

static ARGS_PERCENTILE_INC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "k", ty: "number", desc: "Percentile between 0 and 1 inclusive", optional: false },
];
static EXAMPLES_PERCENTILE_INC: &[&str] = &[
    "=PERCENTILE.INC(A2:A20, 0.9) returns the 90th percentile.",
];

static ARGS_PERCENTOF: &[FnArg] = &[
    FnArg { name: "data_subset", ty: "number_or_range", desc: "The values making up the subset", optional: false },
    FnArg { name: "data_all", ty: "number_or_range", desc: "The values making up the whole set", optional: false },
];
static EXAMPLES_PERCENTOF: &[&str] = &[
    "=PERCENTOF(B2:B5, B2:B20) returns the share the first four values contribute to the whole range.",
];

static ARGS_PERCENTRANK: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "x", ty: "number", desc: "Value whose rank to find", optional: false },
    FnArg { name: "significance", ty: "integer", desc: "Decimal places in the result; defaults to 3", optional: true },
];
static EXAMPLES_PERCENTRANK: &[&str] = &[
    "=PERCENTRANK(A2:A20, 75) is equivalent to =PERCENTRANK.INC(A2:A20, 75).",
];

static ARGS_PERCENTRANK_EXC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "x", ty: "number", desc: "Value whose rank to find", optional: false },
    FnArg { name: "significance", ty: "integer", desc: "Number of decimal places in the result; defaults to 3", optional: true },
];
static EXAMPLES_PERCENTRANK_EXC: &[&str] = &[
    "=PERCENTRANK.EXC(A2:A20, 75) returns the percentile rank of 75 within the range.",
];

static ARGS_PERCENTRANK_INC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "x", ty: "number", desc: "Value whose rank to find", optional: false },
    FnArg { name: "significance", ty: "integer", desc: "Number of decimal places in the result; defaults to 3", optional: true },
];
static EXAMPLES_PERCENTRANK_INC: &[&str] = &[
    "=PERCENTRANK.INC(A2:A20, 75) returns the percentile rank of 75.",
];

static ARGS_PERMUT: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Total number of objects", optional: false },
    FnArg { name: "number_chosen", ty: "integer", desc: "Number of objects selected, where order matters", optional: false },
];
static EXAMPLES_PERMUT: &[&str] = &[
    "=PERMUT(10, 3) returns 720, the number of ways to arrange 3 items from 10.",
];

static ARGS_PERMUTATIONA: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Total number of objects", optional: false },
    FnArg { name: "number_chosen", ty: "integer", desc: "Number of objects to select, where order matters and repetition is allowed", optional: false },
];
static EXAMPLES_PERMUTATIONA: &[&str] = &[
    "=PERMUTATIONA(3, 2) returns 9, because each of 2 positions can hold any of 3 values.",
];

static ARGS_PHI: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value at which to evaluate the standard normal probability density function", optional: false },
];
static EXAMPLES_PHI: &[&str] = &[
    "=PHI(0) returns approximately 0.3989 (the peak of the bell curve).",
];

static ARGS_PI: &[FnArg] = &[
];
static EXAMPLES_PI: &[&str] = &[
    "=PI()*r^2 computes the area of a circle with radius r.",
];

static ARGS_PMT: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value (loan amount)", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Desired balance after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_PMT: &[&str] = &[
    "=PMT(5%/12, 360, -200000) returns the monthly payment for a $200,000 mortgage at 5% over 30 years.",
];

static ARGS_POISSON: &[FnArg] = &[
    FnArg { name: "x", ty: "integer", desc: "Number of events", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Expected number of events (lambda)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for cumulative distribution; FALSE for exact probability", optional: false },
];
static EXAMPLES_POISSON: &[&str] = &[
    "=POISSON(4, 3, FALSE) is equivalent to =POISSON.DIST(4, 3, FALSE).",
];

static ARGS_POISSON_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "integer", desc: "Number of events to evaluate the probability for", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Expected average number of events", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability mass function", optional: false },
];
static EXAMPLES_POISSON_DIST: &[&str] = &[
    "=POISSON.DIST(3, 5, FALSE) returns P(X=3) when the average is 5 events.",
];

static ARGS_POWER: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Base value", optional: false },
    FnArg { name: "power", ty: "number", desc: "Exponent to raise the base to", optional: false },
];
static EXAMPLES_POWER: &[&str] = &[
    "=POWER(2, 10) returns 1024.",
];

static ARGS_PPMT: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "per", ty: "integer", desc: "Period number to calculate the principal portion for (1-based)", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value of the loan", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Desired balance after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_PPMT: &[&str] = &[
    "=PPMT(rate, period, nper, pv) returns the principal for that period.",
];

static ARGS_PRICE: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_PRICE: &[&str] = &[
    "=PRICE(A2, B2, 0.05, 0.04, 100, 2, 0) prices a semiannual bond yielding less than its coupon.",
];

static ARGS_PRICEDISC: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "discount", ty: "number", desc: "Discount rate as a decimal", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_PRICEDISC: &[&str] = &[
    "=PRICEDISC(A2, B2, 0.04, 100, 0) returns the price of a T-bill with a 4% discount rate.",
];

static ARGS_PRICEMAT: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "issue", ty: "date", desc: "Issue date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "yld", ty: "number", desc: "Annual yield as a decimal", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_PRICEMAT: &[&str] = &[
    "=PRICEMAT(A2, B2, C2, 0.05, 0.04, 0) prices a maturity-interest security.",
];

static ARGS_PROB: &[FnArg] = &[
    FnArg { name: "x_range", ty: "range", desc: "Values whose probabilities you know", optional: false },
    FnArg { name: "prob_range", ty: "range", desc: "Probabilities corresponding to each value in x_range", optional: false },
    FnArg { name: "lower_limit", ty: "number", desc: "Lower bound of the range to sum probabilities for", optional: false },
    FnArg { name: "upper_limit", ty: "number", desc: "Upper bound; if omitted, returns the probability that x equals lower_limit", optional: true },
];
static EXAMPLES_PROB: &[&str] = &[
    "=PROB(A2:A6, B2:B6, 2, 4) returns the total probability of values between 2 and 4.",
];

static ARGS_PRODUCT: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range to multiply", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_PRODUCT: &[&str] = &[
    "=PRODUCT(A2:A10) multiplies all values in the range.",
];

static ARGS_PROPER: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to convert to title case (first letter of each word capitalised)", optional: false },
];
static EXAMPLES_PROPER: &[&str] = &[
    "=PROPER(\"john smith\") returns \"John Smith\".",
];

static ARGS_PV: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Interest rate per period", optional: false },
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pmt", ty: "number", desc: "Fixed payment made each period", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Future value after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
];
static EXAMPLES_PV: &[&str] = &[
    "=PV(rate, nper, pmt) returns the lump-sum equivalent value today.",
];

static ARGS_QUARTILE: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "quart", ty: "integer", desc: "Quartile to return: 0=min, 1=25th, 2=50th, 3=75th, 4=max", optional: false },
];
static EXAMPLES_QUARTILE: &[&str] = &[
    "=QUARTILE(A2:A20, 1) is equivalent to =QUARTILE.INC(A2:A20, 1).",
];

static ARGS_QUARTILE_EXC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "quart", ty: "integer", desc: "Quartile to return: 1=25th, 2=50th, 3=75th percentile (exclusive)", optional: false },
];
static EXAMPLES_QUARTILE_EXC: &[&str] = &[
    "=QUARTILE.EXC(A2:A20, 1) returns the first quartile (25th percentile, exclusive).",
];

static ARGS_QUARTILE_INC: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "quart", ty: "integer", desc: "Quartile to return: 0=min, 1=25th, 2=50th, 3=75th, 4=max", optional: false },
];
static EXAMPLES_QUARTILE_INC: &[&str] = &[
    "=QUARTILE.INC(A2:A20, 1) returns the 25th percentile.",
];

static ARGS_QUOTIENT: &[FnArg] = &[
    FnArg { name: "numerator", ty: "number", desc: "Dividend", optional: false },
    FnArg { name: "denominator", ty: "number", desc: "Divisor", optional: false },
];
static EXAMPLES_QUOTIENT: &[&str] = &[
    "=QUOTIENT(10, 3) returns 3 (10 ÷ 3 = 3 remainder 1).",
];

static ARGS_RADIANS: &[FnArg] = &[
    FnArg { name: "angle", ty: "number", desc: "Angle in degrees to convert to radians", optional: false },
];
static EXAMPLES_RADIANS: &[&str] = &[
    "=RADIANS(180) returns π ≈ 3.14159.",
];

static ARGS_RAND: &[FnArg] = &[
];
static EXAMPLES_RAND: &[&str] = &[
    "=INT(RAND()*100)+1 returns a random integer from 1 to 100.",
];

static ARGS_RANDARRAY: &[FnArg] = &[
    FnArg { name: "rows", ty: "integer", desc: "Number of rows in the output array", optional: false },
    FnArg { name: "columns", ty: "integer", desc: "Number of columns; defaults to 1", optional: true },
    FnArg { name: "min", ty: "number", desc: "Minimum value; defaults to 0", optional: true },
    FnArg { name: "max", ty: "number", desc: "Maximum value; defaults to 1", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE to return integers; FALSE for decimals (default)", optional: false },
];
static EXAMPLES_RANDARRAY: &[&str] = &[
    "=RANDARRAY(5, 3, 1, 100, TRUE) fills a 5×3 block with random integers from 1 to 100.",
];

static ARGS_RANDBETWEEN: &[FnArg] = &[
    FnArg { name: "bottom", ty: "integer", desc: "Smallest integer that can be returned", optional: false },
    FnArg { name: "top", ty: "integer", desc: "Largest integer that can be returned", optional: false },
];
static EXAMPLES_RANDBETWEEN: &[&str] = &[
    "=RANDBETWEEN(1, 6) simulates rolling a six-sided die.",
];

static ARGS_RANK: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to rank", optional: false },
    FnArg { name: "ref", ty: "range", desc: "List of numbers to rank against", optional: false },
    FnArg { name: "order", ty: "integer", desc: "0 or omitted=descending; any other value=ascending", optional: true },
];
static EXAMPLES_RANK: &[&str] = &[
    "=RANK(A2, A2:A10) is equivalent to =RANK.EQ(A2, A2:A10).",
];

static ARGS_RANK_AVG: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to rank", optional: false },
    FnArg { name: "ref", ty: "range", desc: "List of numbers to rank against", optional: false },
    FnArg { name: "order", ty: "integer", desc: "0 or omitted ranks in descending order; any other value ranks ascending", optional: true },
];
static EXAMPLES_RANK_AVG: &[&str] = &[
    "=RANK.AVG(A2, A$2:A$100, 0) returns A2's rank in descending order.",
];

static ARGS_RANK_EQ: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to rank", optional: false },
    FnArg { name: "ref", ty: "range", desc: "List of numbers to rank against", optional: false },
    FnArg { name: "order", ty: "integer", desc: "0 or omitted ranks descending; any other value ranks ascending", optional: true },
];
static EXAMPLES_RANK_EQ: &[&str] = &[
    "=RANK.EQ(A2, A$2:A$100, 0) returns A2's descending rank.",
];

static ARGS_RATE: &[FnArg] = &[
    FnArg { name: "nper", ty: "integer", desc: "Total number of payment periods", optional: false },
    FnArg { name: "pmt", ty: "number", desc: "Fixed payment per period", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Future value after the last payment; defaults to 0", optional: true },
    FnArg { name: "type", ty: "integer", desc: "0 for end-of-period payments; 1 for beginning-of-period", optional: true },
    FnArg { name: "guess", ty: "number", desc: "Starting estimate for the rate; defaults to 0.1", optional: true },
];
static EXAMPLES_RATE: &[&str] = &[
    "=RATE(nper, pmt, pv) returns the per-period rate; multiply by 12 for an annual figure.",
];

static ARGS_RECEIVED: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "investment", ty: "number", desc: "Amount invested at settlement", optional: false },
    FnArg { name: "discount", ty: "number", desc: "Discount rate as a decimal", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_RECEIVED: &[&str] = &[
    "=RECEIVED(A2, B2, 1000, 0.04, 0) returns what you collect when the security matures.",
];

static ARGS_REDUCE: &[FnArg] = &[
    FnArg { name: "initial_value", ty: "any", desc: "Starting value for the accumulator", optional: false },
    FnArg { name: "array", ty: "array", desc: "Array or range to iterate over", optional: false },
    FnArg { name: "...", ty: "function", desc: "LAMBDA(accumulator, value) that returns the new accumulator; the final accumulator is the result", optional: false },
];
static EXAMPLES_REDUCE: &[&str] = &[
    "=REDUCE(0, A2:A10, LAMBDA(acc, x, IF(x>100, acc+x, acc))) sums only values over 100.",
];

static ARGS_REGEXEXTRACT: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to search in", optional: false },
    FnArg { name: "pattern", ty: "text", desc: "Regular expression pattern to match", optional: false },
    FnArg { name: "return_mode", ty: "integer", desc: "0=first match (default), 1=all matches, 2=capture groups", optional: true },
    FnArg { name: "...", ty: "integer", desc: "Which occurrence to return when return_mode is 0", optional: false },
];
static EXAMPLES_REGEXEXTRACT: &[&str] = &[
    "=REGEXEXTRACT(A2, \"\\d{5}\") returns the first 5-digit sequence in A2.",
];

static ARGS_REGEXREPLACE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to modify", optional: false },
    FnArg { name: "pattern", ty: "text", desc: "Regular expression pattern to find", optional: false },
    FnArg { name: "replacement", ty: "text", desc: "Replacement string; use \\1, \\2 etc. for capture group references", optional: false },
    FnArg { name: "occurrence", ty: "integer", desc: "Which match to replace; 0 or omitted replaces all", optional: true },
    FnArg { name: "case_sensitivity", ty: "integer", desc: "0=case-sensitive (default), 1=case-insensitive", optional: true },
];
static EXAMPLES_REGEXREPLACE: &[&str] = &[
    "=REGEXREPLACE(A2, \"[^a-zA-Z0-9]\", \"\") strips all non-alphanumeric characters.",
];

static ARGS_REGEXTEST: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to test", optional: false },
    FnArg { name: "pattern", ty: "text", desc: "Regular expression pattern to test against", optional: false },
    FnArg { name: "case_sensitivity", ty: "integer", desc: "0=case-sensitive (default), 1=case-insensitive", optional: true },
];
static EXAMPLES_REGEXTEST: &[&str] = &[
    "=REGEXTEST(A2, \"^\\d{5}(-\\d{4})?$\") returns TRUE for a valid US ZIP code.",
];

static ARGS_REPLACE: &[FnArg] = &[
    FnArg { name: "old_text", ty: "text", desc: "Original string", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based position of the first character to replace", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "Number of characters to remove from old_text", optional: false },
    FnArg { name: "new_text", ty: "text", desc: "String to insert in place of the removed characters", optional: false },
];
static EXAMPLES_REPLACE: &[&str] = &[
    "=REPLACE(A2, 4, 2, \"XX\") replaces characters 4–5 with \"XX\".",
];

static ARGS_REPLACEB: &[FnArg] = &[
    FnArg { name: "old_text", ty: "text", desc: "Original string", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based position of the first character to replace", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "Number of characters to remove from old_text", optional: false },
    FnArg { name: "new_text", ty: "text", desc: "String to insert in place of the removed characters", optional: false },
];
static EXAMPLES_REPLACEB: &[&str] = &[
    "=REPLACEB(A2, 3, 2, \"AB\") replaces 2 characters starting at position 3.",
];

static ARGS_REPT: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to repeat", optional: false },
    FnArg { name: "number_times", ty: "integer", desc: "Number of times to repeat the string", optional: false },
];
static EXAMPLES_REPT: &[&str] = &[
    "=REPT(\"|\", A2) creates a bar whose length matches the value in A2.",
];

static ARGS_RIGHT: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Number of characters to extract from the end; defaults to 1", optional: false },
];
static EXAMPLES_RIGHT: &[&str] = &[
    "=RIGHT(A2, 4) returns the last 4 characters.",
];

static ARGS_RIGHTB: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Source string", optional: false },
    FnArg { name: "num_chars", ty: "integer", desc: "How many characters to take from the end; defaults to 1 when omitted", optional: true },
];
static EXAMPLES_RIGHTB: &[&str] = &[
    "=RIGHTB(A2, 4) returns the rightmost 4 characters.",
];

static ARGS_ROMAN: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Positive integer to convert to a Roman numeral", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Style: 0=classic (default), 1 through 4 progressively abbreviate", optional: false },
];
static EXAMPLES_ROMAN: &[&str] = &[
    "=ROMAN(2024) returns \"MMXXIV\".",
];

static ARGS_ROUND: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round", optional: false },
    FnArg { name: "num_digits", ty: "integer", desc: "Decimal places to round to; negative rounds left of the decimal point", optional: false },
];
static EXAMPLES_ROUND: &[&str] = &[
    "=ROUND(3.14159, 2) returns 3.14.",
];

static ARGS_ROUNDDOWN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round toward zero", optional: false },
    FnArg { name: "num_digits", ty: "integer", desc: "Decimal places to keep; negative rounds left of the decimal point", optional: false },
];
static EXAMPLES_ROUNDDOWN: &[&str] = &[
    "=ROUNDDOWN(3.79, 1) returns 3.7.",
];

static ARGS_ROUNDUP: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to round away from zero", optional: false },
    FnArg { name: "num_digits", ty: "integer", desc: "Decimal places to keep; negative rounds left of the decimal point", optional: false },
];
static EXAMPLES_ROUNDUP: &[&str] = &[
    "=ROUNDUP(3.21, 1) returns 3.3.",
];

static ARGS_ROW: &[FnArg] = &[
    FnArg { name: "reference", ty: "reference", desc: "Cell or range whose row number to return; uses the formula cell if omitted", optional: false },
];
static EXAMPLES_ROW: &[&str] = &[
    "=ROW(A5) returns 5; =ROW() in cell B3 returns 3.",
];

static ARGS_ROWS: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Range or array whose row count you want", optional: false },
];
static EXAMPLES_ROWS: &[&str] = &[
    "=ROWS(A1:A10) returns 10.",
];

static ARGS_RRI: &[FnArg] = &[
    FnArg { name: "nper", ty: "integer", desc: "Number of periods", optional: false },
    FnArg { name: "pv", ty: "number", desc: "Present value", optional: false },
    FnArg { name: "fv", ty: "number", desc: "Future value", optional: false },
];
static EXAMPLES_RRI: &[&str] = &[
    "=RRI(5, 100, 150) returns the per-period growth rate over 5 periods.",
];

static ARGS_RSQ: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent (y) data points", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent (x) data points, same count as known_ys", optional: false },
];
static EXAMPLES_RSQ: &[&str] = &[
    "=RSQ(B2:B20, A2:A20) returns R² for the linear relationship.",
];

static ARGS_SCAN: &[FnArg] = &[
    FnArg { name: "initial_value", ty: "any", desc: "Starting accumulator value", optional: false },
    FnArg { name: "array", ty: "array", desc: "Array or range to iterate over", optional: false },
    FnArg { name: "...", ty: "function", desc: "LAMBDA(accumulator, value) that returns the new accumulator; each intermediate accumulator is collected into the output array", optional: false },
];
static EXAMPLES_SCAN: &[&str] = &[
    "=SCAN(0, A2:A10, LAMBDA(acc, x, acc+x)) returns the running sum at each row.",
];

static ARGS_SEARCH: &[FnArg] = &[
    FnArg { name: "find_text", ty: "text", desc: "Substring to locate; supports the wildcards ? and *", optional: false },
    FnArg { name: "within_text", ty: "text", desc: "String to search inside", optional: false },
    FnArg { name: "...", ty: "integer", desc: "1-based character position to start from; defaults to 1", optional: false },
];
static EXAMPLES_SEARCH: &[&str] = &[
    "=SEARCH(\"ap*e\", A2) finds \"apple\", \"ape\", or \"Appetite\" in A2.",
];

static ARGS_SEARCHB: &[FnArg] = &[
    FnArg { name: "find_text", ty: "text", desc: "Substring to locate; supports the wildcards ? and *", optional: false },
    FnArg { name: "within_text", ty: "text", desc: "String to search inside", optional: false },
    FnArg { name: "start_num", ty: "integer", desc: "1-based character position to start from; defaults to 1", optional: true },
];
static EXAMPLES_SEARCHB: &[&str] = &[
    "=SEARCHB(\"A\", A2) returns the position of the first case-insensitive match of \"A\".",
];

static ARGS_SEC: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians", optional: false },
];
static EXAMPLES_SEC: &[&str] = &[
    "=SEC(0) returns 1.",
];

static ARGS_SECH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_SECH: &[&str] = &[
    "=SECH(1) returns approximately 0.648.",
];

static ARGS_SECOND: &[FnArg] = &[
    FnArg { name: "serial_number", ty: "date_or_time", desc: "Time or date-time value from which to extract the seconds (0-59)", optional: false },
];
static EXAMPLES_SECOND: &[&str] = &[
    "=SECOND(A2) returns 45 if A2 contains 10:15:45.",
];

static ARGS_SEQUENCE: &[FnArg] = &[
    FnArg { name: "rows", ty: "integer", desc: "Number of rows in the output array", optional: false },
    FnArg { name: "columns", ty: "integer", desc: "Number of columns; defaults to 1", optional: true },
    FnArg { name: "start", ty: "number", desc: "First value in the sequence; defaults to 1", optional: true },
    FnArg { name: "...", ty: "number", desc: "Step between consecutive values; defaults to 1", optional: false },
];
static EXAMPLES_SEQUENCE: &[&str] = &[
    "=SEQUENCE(5, 1, 1, 2) returns 1, 3, 5, 7, 9 in a column.",
];

static ARGS_SERIESSUM: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value fed into the power series", optional: false },
    FnArg { name: "n", ty: "number", desc: "Starting exponent applied to x", optional: false },
    FnArg { name: "m", ty: "number", desc: "Amount the exponent grows by for each successive term", optional: false },
    FnArg { name: "coefficients", ty: "range", desc: "Multipliers for each term; the count determines how many terms the series has", optional: false },
];
static EXAMPLES_SERIESSUM: &[&str] = &[
    "=SERIESSUM(x, 0, 1, coefficients) evaluates the polynomial at x using the given coefficient array.",
];

static ARGS_SHEET: &[FnArg] = &[
    FnArg { name: "...", ty: "any", desc: "Sheet name or reference whose index to return; returns the current sheet index if omitted", optional: false },
];
static EXAMPLES_SHEET: &[&str] = &[
    "=SHEET() returns the index number of the current sheet.",
];

static ARGS_SHEETS: &[FnArg] = &[
    FnArg { name: "...", ty: "reference", desc: "Reference whose sheet count to return; returns the total workbook sheet count if omitted", optional: false },
];
static EXAMPLES_SHEETS: &[&str] = &[
    "=SHEETS() returns how many sheets the workbook contains.",
];

static ARGS_SIGN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value whose sign to return: -1 for negative, 0 for zero, 1 for positive", optional: false },
];
static EXAMPLES_SIGN: &[&str] = &[
    "=SIGN(-5) returns -1; =SIGN(0) returns 0.",
];

static ARGS_SIN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians", optional: false },
];
static EXAMPLES_SIN: &[&str] = &[
    "=SIN(PI()/2) returns 1 (sine of 90°).",
];

static ARGS_SINH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_SINH: &[&str] = &[
    "=SINH(1) returns approximately 1.175.",
];

static ARGS_SKEW: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_SKEW: &[&str] = &[
    "=SKEW(A2:A100) returns the sample skewness.",
];

static ARGS_SKEW_P: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treats data as the whole population)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_SKEW_P: &[&str] = &[
    "=SKEW.P(A2:A100).",
];

static ARGS_SLN: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Initial cost of the asset", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at the end of its useful life", optional: false },
    FnArg { name: "life", ty: "integer", desc: "Number of periods in the asset's useful life", optional: false },
];
static EXAMPLES_SLN: &[&str] = &[
    "=SLN(10000, 1000, 5) returns $1,800 per year for a $10,000 asset with $1,000 salvage value and a 5-year life.",
];

static ARGS_SLOPE: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent (y) data points", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent (x) data points, same count as known_ys", optional: false },
];
static EXAMPLES_SLOPE: &[&str] = &[
    "=SLOPE(B2:B20, A2:A20) returns the slope coefficient.",
];

static ARGS_SMALL: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Values to search", optional: false },
    FnArg { name: "k", ty: "integer", desc: "Rank from the bottom (1 returns the minimum)", optional: false },
];
static EXAMPLES_SMALL: &[&str] = &[
    "=SMALL(A2:A100, 2) returns the second-smallest value.",
];

static ARGS_SORT: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to sort", optional: false },
    FnArg { name: "sort_index", ty: "integer", desc: "Column (or row) index to sort by; defaults to 1", optional: true },
    FnArg { name: "sort_order", ty: "integer", desc: "1 for ascending (default), -1 for descending", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE to sort by row instead of by column", optional: false },
];
static EXAMPLES_SORT: &[&str] = &[
    "=SORT(A2:B20, 2, -1) sorts by column B in descending order.",
];

static ARGS_SORTBY: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to sort", optional: false },
    FnArg { name: "by_array", ty: "array", desc: "Array to sort on (same height as array for row sort)", optional: true },
    FnArg { name: "sort_order", ty: "integer", desc: "1 for ascending, -1 for descending", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional sort-key/order pairs", optional: false },
];
static EXAMPLES_SORTBY: &[&str] = &[
    "=SORTBY(A2:A10, B2:B10) sorts the names in A2:A10 by the scores in B2:B10.",
];

static ARGS_SQRT: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Non-negative value whose square root you want", optional: false },
];
static EXAMPLES_SQRT: &[&str] = &[
    "=SQRT(16) returns 4.",
];

static ARGS_SQRTPI: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Non-negative multiplier of π inside the square root", optional: false },
];
static EXAMPLES_SQRTPI: &[&str] = &[
    "=SQRTPI(1) returns √π ≈ 1.772.",
];

static ARGS_STANDARDIZE: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to normalize", optional: false },
    FnArg { name: "mean", ty: "number", desc: "Mean of the distribution", optional: false },
    FnArg { name: "standard_dev", ty: "number", desc: "Standard deviation (must be positive)", optional: false },
];
static EXAMPLES_STANDARDIZE: &[&str] = &[
    "=STANDARDIZE(A2, AVERAGE(A$2:A$100), STDEV(A$2:A$100)) returns the z-score.",
];

static ARGS_STDEV: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treated as a sample)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEV: &[&str] = &[
    "=STDEV(A2:A20) returns the sample standard deviation of the range.",
];

static ARGS_STDEV_P: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treats data as the whole population)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEV_P: &[&str] = &[
    "=STDEV.P(A2:A100).",
];

static ARGS_STDEV_S: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treats data as a sample)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEV_S: &[&str] = &[
    "=STDEV.S(A2:A20).",
];

static ARGS_STDEVA: &[FnArg] = &[
    FnArg { name: "number1", ty: "any", desc: "First value or range; text and FALSE count as 0, TRUE as 1", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEVA: &[&str] = &[
    "=STDEVA(A2:A20).",
];

static ARGS_STDEVP: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treated as the whole population)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEVP: &[&str] = &[
    "=STDEVP(A2:A20) is equivalent to =STDEV.P(A2:A20).",
];

static ARGS_STDEVPA: &[FnArg] = &[
    FnArg { name: "number1", ty: "any", desc: "First value or range; text and FALSE count as 0, TRUE as 1 (whole population)", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_STDEVPA: &[&str] = &[
    "=STDEVPA(A2:A100).",
];

static ARGS_STEYX: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Dependent (y) data points", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Independent (x) data points, same count as known_ys", optional: false },
];
static EXAMPLES_STEYX: &[&str] = &[
    "=STEYX(B2:B20, A2:A20) returns the standard error of the estimate.",
];

static ARGS_SUBSTITUTE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Original string", optional: false },
    FnArg { name: "old_text", ty: "text", desc: "Substring to find and replace (case-sensitive)", optional: false },
    FnArg { name: "new_text", ty: "text", desc: "Replacement string", optional: true },
    FnArg { name: "instance_num", ty: "integer", desc: "Which occurrence to replace; replaces all occurrences if omitted", optional: true },
];
static EXAMPLES_SUBSTITUTE: &[&str] = &[
    "=SUBSTITUTE(A2, \" \", \"_\") replaces all spaces with underscores.",
];

static ARGS_SUBTOTAL: &[FnArg] = &[
    FnArg { name: "function_num", ty: "integer", desc: "Function code: 1-11 include manually hidden rows; 101-111 exclude them (e.g. 9 or 109 = SUM, 1 or 101 = AVERAGE)", optional: false },
    FnArg { name: "ref1", ty: "range", desc: "First range to include", optional: false },
    FnArg { name: "...", ty: "range", desc: "Additional ranges", optional: false },
];
static EXAMPLES_SUBTOTAL: &[&str] = &[
    "=SUBTOTAL(9, A2:A100) sums only visible rows.",
];

static ARGS_SUM: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range to add", optional: false },
    FnArg { name: "number2", ty: "number_or_range", desc: "Second value or range", optional: true },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_SUM: &[&str] = &[
    "=SUM(A2:A100) returns the total of the entire range.",
];

static ARGS_SUMIF: &[FnArg] = &[
    FnArg { name: "range", ty: "range", desc: "Cells to evaluate against the condition", optional: false },
    FnArg { name: "criteria", ty: "any", desc: "Condition to match, e.g. \">100\" or \"East\"", optional: false },
    FnArg { name: "sum_range", ty: "range", desc: "Cells to sum; defaults to range if omitted", optional: true },
];
static EXAMPLES_SUMIF: &[&str] = &[
    "=SUMIF(B2:B100, \"West\", C2:C100) sums C where B is \"West\".",
];

static ARGS_SUMIFS: &[FnArg] = &[
    FnArg { name: "sum_range", ty: "range", desc: "Cells to sum", optional: false },
    FnArg { name: "range1", ty: "range", desc: "First criteria range", optional: false },
    FnArg { name: "criteria1", ty: "any", desc: "Condition for range1", optional: true },
    FnArg { name: "range2", ty: "range", desc: "Second criteria range", optional: true },
    FnArg { name: "criteria2", ty: "any", desc: "Condition for range2", optional: true },
];
static EXAMPLES_SUMIFS: &[&str] = &[
    "=SUMIFS(C2:C100, B2:B100, \"West\", D2:D100, \"Widgets\") sums C where both conditions are met.",
];

static ARGS_SUMPRODUCT: &[FnArg] = &[
    FnArg { name: "array1", ty: "array", desc: "First array", optional: false },
    FnArg { name: "...", ty: "array", desc: "Additional arrays to multiply element-wise before summing; all must be the same size", optional: false },
];
static EXAMPLES_SUMPRODUCT: &[&str] = &[
    "=SUMPRODUCT((C2:C10=\"West\")*(D2:D10)) sums D where C is \"West\".",
];

static ARGS_SUMSQ: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_SUMSQ: &[&str] = &[
    "=SUMSQ(3, 4) returns 25 (9 + 16).",
];

static ARGS_SUMX2MY2: &[FnArg] = &[
    FnArg { name: "array_x", ty: "number_or_range", desc: "X values", optional: false },
    FnArg { name: "array_y", ty: "number_or_range", desc: "Y values, same count as array_x", optional: false },
];
static EXAMPLES_SUMX2MY2: &[&str] = &[
    "=SUMX2MY2(A2:A5, B2:B5) computes Σ(A²−B²).",
];

static ARGS_SUMX2PY2: &[FnArg] = &[
    FnArg { name: "array_x", ty: "number_or_range", desc: "X values", optional: false },
    FnArg { name: "array_y", ty: "number_or_range", desc: "Y values, same count as array_x", optional: false },
];
static EXAMPLES_SUMX2PY2: &[&str] = &[
    "=SUMX2PY2(A2:A5, B2:B5) computes Σ(A²+B²).",
];

static ARGS_SUMXMY2: &[FnArg] = &[
    FnArg { name: "array_x", ty: "number_or_range", desc: "X values", optional: false },
    FnArg { name: "array_y", ty: "number_or_range", desc: "Y values, same count as array_x", optional: false },
];
static EXAMPLES_SUMXMY2: &[&str] = &[
    "=SUMXMY2(predicted, actual) returns Σ(pred−actual)².",
];

static ARGS_SWITCH: &[FnArg] = &[
    FnArg { name: "expression", ty: "any", desc: "Value to compare against each case", optional: false },
    FnArg { name: "val1/result1", ty: "any", desc: "First value to match and its result (passed as consecutive arguments)", optional: true },
    FnArg { name: "val2/result2", ty: "any", desc: "Second value/result pair", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional pairs; if the last argument has no matching value, it is treated as the default", optional: false },
];
static EXAMPLES_SWITCH: &[&str] = &[
    "=SWITCH(A2, 1, \"Low\", 2, \"Medium\", 3, \"High\", \"Unknown\").",
];

static ARGS_SYD: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Initial cost of the asset", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at end of useful life", optional: false },
    FnArg { name: "life", ty: "integer", desc: "Number of periods in the asset's useful life", optional: false },
    FnArg { name: "period", ty: "integer", desc: "Period to calculate depreciation for", optional: false },
];
static EXAMPLES_SYD: &[&str] = &[
    "=SYD(cost, salvage, life, period).",
];

static ARGS_T: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression to test; returns the text if it is a string, otherwise an empty string", optional: false },
];
static EXAMPLES_T: &[&str] = &[
    "=T(A2) returns A2's text if it is text, otherwise \"\".",
];

static ARGS_T_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Point at which to evaluate the distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom; at least 1", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution function; FALSE for the probability density function", optional: false },
];
static EXAMPLES_T_DIST: &[&str] = &[
    "=T.DIST(2.0, 10, TRUE) returns the left-tail probability with 10 degrees of freedom.",
];

static ARGS_T_DIST_2T: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Point at which to evaluate the distribution; must be non-negative", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom; at least 1", optional: false },
];
static EXAMPLES_T_DIST_2T: &[&str] = &[
    "=T.DIST.2T(2.0, 10) returns the two-tailed p-value.",
];

static ARGS_T_DIST_RT: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Point at which to evaluate the distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom; at least 1", optional: false },
];
static EXAMPLES_T_DIST_RT: &[&str] = &[
    "=T.DIST.RT(2.0, 10) returns the right-tail p-value.",
];

static ARGS_T_INV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Left-tail probability between 0 and 1 for the t-distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom; at least 1", optional: false },
];
static EXAMPLES_T_INV: &[&str] = &[
    "=T.INV(0.95, 10) returns the one-tailed 95th-percentile t-value.",
];

static ARGS_T_INV_2T: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Two-tailed probability between 0 and 1 for the t-distribution", optional: false },
    FnArg { name: "deg_freedom", ty: "integer", desc: "Number of degrees of freedom; at least 1", optional: false },
];
static EXAMPLES_T_INV_2T: &[&str] = &[
    "=T.INV.2T(0.05, 10) returns the critical value for a 5% two-tailed test with 10 degrees of freedom.",
];

static ARGS_T_TEST: &[FnArg] = &[
    FnArg { name: "array1", ty: "range", desc: "The first data set", optional: false },
    FnArg { name: "array2", ty: "range", desc: "The second data set", optional: false },
    FnArg { name: "tails", ty: "integer", desc: "Number of distribution tails: 1 for one-tailed, 2 for two-tailed", optional: false },
    FnArg { name: "type", ty: "integer", desc: "Test kind: 1 paired, 2 two-sample equal variance, 3 two-sample unequal variance", optional: false },
];
static EXAMPLES_T_TEST: &[&str] = &[
    "=T.TEST(A2:A20, B2:B20, 2, 2) performs a two-tailed, two-sample t-test.",
];

static ARGS_TAKE: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Source array", optional: false },
    FnArg { name: "rows", ty: "integer", desc: "Rows to take from the top; negative takes from the bottom", optional: false },
    FnArg { name: "...", ty: "integer", desc: "Columns to take from the left; negative takes from the right", optional: false },
];
static EXAMPLES_TAKE: &[&str] = &[
    "=TAKE(A2:D100, 5) returns the first 5 rows; =TAKE(A2:D100, -5) returns the last 5.",
];

static ARGS_TAN: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Angle in radians", optional: false },
];
static EXAMPLES_TAN: &[&str] = &[
    "=TAN(PI()/4) returns 1 (tangent of 45°).",
];

static ARGS_TANH: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Any real number", optional: false },
];
static EXAMPLES_TANH: &[&str] = &[
    "=TANH(1) returns approximately 0.762.",
];

static ARGS_TBILLEQ: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the T-bill", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the T-bill", optional: false },
    FnArg { name: "discount", ty: "number", desc: "Discount rate as a decimal", optional: false },
];
static EXAMPLES_TBILLEQ: &[&str] = &[
    "=TBILLEQ(settlement, maturity, discount) returns the equivalent annual yield.",
];

static ARGS_TBILLPRICE: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the T-bill", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the T-bill", optional: false },
    FnArg { name: "discount", ty: "number", desc: "Discount rate as a decimal", optional: false },
];
static EXAMPLES_TBILLPRICE: &[&str] = &[
    "=TBILLPRICE(settlement, maturity, discount).",
];

static ARGS_TBILLYIELD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the T-bill", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the T-bill", optional: false },
    FnArg { name: "price", ty: "number", desc: "Price per $100 face value", optional: false },
];
static EXAMPLES_TBILLYIELD: &[&str] = &[
    "=TBILLYIELD(settlement, maturity, pr).",
];

static ARGS_TDIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate (non-negative)", optional: false },
    FnArg { name: "degrees_freedom", ty: "integer", desc: "Degrees of freedom", optional: false },
    FnArg { name: "tails", ty: "integer", desc: "1 for one-tailed; 2 for two-tailed", optional: false },
];
static EXAMPLES_TDIST: &[&str] = &[
    "=TDIST(2.5, 10, 2) is equivalent to =T.DIST.2T(2.5, 10).",
];

static ARGS_TEXT: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Numeric value or date to format", optional: false },
    FnArg { name: "format_text", ty: "text", desc: "Excel format code that controls the output, e.g. \"0.00\" or \"MMM YYYY\"", optional: false },
];
static EXAMPLES_TEXT: &[&str] = &[
    "=\"Revenue: \"&TEXT(A2, \"$#,##0.00\") produces \"Revenue: $1,234.56\".",
];

static ARGS_TEXTAFTER: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to search in", optional: false },
    FnArg { name: "delimiter", ty: "text", desc: "Marker to search for", optional: false },
    FnArg { name: "instance_num", ty: "integer", desc: "Which occurrence to use; negative counts from the end", optional: true },
    FnArg { name: "match_mode", ty: "integer", desc: "0=case-sensitive (default), 1=case-insensitive", optional: true },
    FnArg { name: "match_end", ty: "logical", desc: "TRUE treats the end of the string as an implicit delimiter", optional: true },
    FnArg { name: "if_not_found", ty: "any", desc: "Value to return when the delimiter is not found", optional: true },
];
static EXAMPLES_TEXTAFTER: &[&str] = &[
    "=TEXTAFTER(A2, \"@\") returns everything after the first \"@\".",
];

static ARGS_TEXTBEFORE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to search in", optional: false },
    FnArg { name: "delimiter", ty: "text", desc: "Marker to search for", optional: false },
    FnArg { name: "instance_num", ty: "integer", desc: "Which occurrence to use; negative counts from the end", optional: true },
    FnArg { name: "match_mode", ty: "integer", desc: "0=case-sensitive (default), 1=case-insensitive", optional: true },
    FnArg { name: "match_end", ty: "logical", desc: "TRUE treats the start of the string as an implicit delimiter", optional: true },
    FnArg { name: "if_not_found", ty: "any", desc: "Value to return when the delimiter is not found", optional: true },
];
static EXAMPLES_TEXTBEFORE: &[&str] = &[
    "=TEXTBEFORE(A2, \"@\") returns the username portion of an email address.",
];

static ARGS_TEXTJOIN: &[FnArg] = &[
    FnArg { name: "delimiter", ty: "text", desc: "Separator to place between each joined value", optional: false },
    FnArg { name: "ignore_empty", ty: "logical", desc: "TRUE to skip empty cells; FALSE to include them as empty strings", optional: true },
    FnArg { name: "text1", ty: "any", desc: "First value or range to join", optional: true },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_TEXTJOIN: &[&str] = &[
    "=TEXTJOIN(\", \", TRUE, A2:A10) produces \"Alice, Bob, Carol\" (skipping any blanks).",
];

static ARGS_TEXTSPLIT: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to split", optional: false },
    FnArg { name: "col_delimiter", ty: "text", desc: "Character (or array of characters) that separates columns", optional: false },
    FnArg { name: "row_delimiter", ty: "text", desc: "Character that separates rows; omit for a single-row result", optional: true },
    FnArg { name: "ignore_empty", ty: "logical", desc: "TRUE to treat consecutive delimiters as one", optional: true },
    FnArg { name: "match_mode", ty: "integer", desc: "0=case-sensitive (default), 1=case-insensitive", optional: true },
    FnArg { name: "...", ty: "any", desc: "Pad value used to fill in shorter rows; defaults to #N/A", optional: false },
];
static EXAMPLES_TEXTSPLIT: &[&str] = &[
    "=TEXTSPLIT(A2, \",\") splits comma-separated values into individual cells.",
];

static ARGS_TIME: &[FnArg] = &[
    FnArg { name: "hour", ty: "integer", desc: "Hour component (0-23)", optional: false },
    FnArg { name: "minute", ty: "integer", desc: "Minute component (0-59)", optional: false },
    FnArg { name: "second", ty: "integer", desc: "Second component (0-59)", optional: false },
];
static EXAMPLES_TIME: &[&str] = &[
    "=TIME(14, 30, 0) returns 2:30 PM.",
];

static ARGS_TIMEVALUE: &[FnArg] = &[
    FnArg { name: "time_text", ty: "text", desc: "Time expressed as a recognisable text string, e.g. \"2:30 PM\"", optional: false },
];
static EXAMPLES_TIMEVALUE: &[&str] = &[
    "=TIMEVALUE(\"14:30:00\") returns 0.6042, the fraction of a 24-hour day.",
];

static ARGS_TINV: &[FnArg] = &[
    FnArg { name: "probability", ty: "number", desc: "Two-tailed probability between 0 and 1", optional: false },
    FnArg { name: "degrees_freedom", ty: "integer", desc: "Degrees of freedom", optional: false },
];
static EXAMPLES_TINV: &[&str] = &[
    "=TINV(0.05, 10) is equivalent to =T.INV.2T(0.05, 10).",
];

static ARGS_TOCOL: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to collapse into a single column", optional: false },
    FnArg { name: "ignore", ty: "integer", desc: "0=keep everything (default), 1=ignore blanks, 2=ignore errors, 3=ignore both", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE scans by row (left to right, top to bottom); FALSE scans by column (default)", optional: false },
];
static EXAMPLES_TOCOL: &[&str] = &[
    "=TOCOL(A1:D5) stacks all 20 values into one column.",
];

static ARGS_TODAY: &[FnArg] = &[
];
static EXAMPLES_TODAY: &[&str] = &[
    "=TODAY()-A2 gives the number of days since the date in A2.",
];

static ARGS_TOROW: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to collapse into a single row", optional: false },
    FnArg { name: "ignore", ty: "integer", desc: "0=keep everything (default), 1=ignore blanks, 2=ignore errors, 3=ignore both", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE scans by column; FALSE scans by row (default)", optional: false },
];
static EXAMPLES_TOROW: &[&str] = &[
    "=TOROW(A1:D5) returns all 20 values in a single row.",
];

static ARGS_TRANSPOSE: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to flip so rows become columns and vice versa", optional: false },
];
static EXAMPLES_TRANSPOSE: &[&str] = &[
    "=TRANSPOSE(A1:A12) returns a 12-column, 1-row array.",
];

static ARGS_TREND: &[FnArg] = &[
    FnArg { name: "known_ys", ty: "number_or_range", desc: "Known dependent values", optional: false },
    FnArg { name: "known_xs", ty: "number_or_range", desc: "Known independent values; defaults to 1, 2, 3...", optional: true },
    FnArg { name: "new_xs", ty: "number_or_range", desc: "New x values for which to predict y", optional: true },
    FnArg { name: "const", ty: "logical", desc: "TRUE (default) fits the intercept; FALSE forces it to zero", optional: true },
];
static EXAMPLES_TREND: &[&str] = &[
    "=TREND(B2:B6, A2:A6, A7:A10) predicts future values along the fitted line.",
];

static ARGS_TRIM: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to remove leading, trailing, and extra interior spaces from", optional: false },
];
static EXAMPLES_TRIM: &[&str] = &[
    "=TRIM(A2) normalizes spacing in the text.",
];

static ARGS_TRIMMEAN: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "percent", ty: "number", desc: "Fraction of data points to exclude from each end (e.g. 0.1 trims 5% from each end)", optional: false },
];
static EXAMPLES_TRIMMEAN: &[&str] = &[
    "=TRIMMEAN(A2:A20, 0.2) averages after dropping the top and bottom 10%.",
];

static ARGS_TRIMRANGE: &[FnArg] = &[
    FnArg { name: "range", ty: "range", desc: "Range to trim", optional: false },
    FnArg { name: "trim_rows", ty: "logical", desc: "TRUE removes blank rows at the top and bottom edges", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE removes blank columns at the left and right edges", optional: false },
];
static EXAMPLES_TRIMRANGE: &[&str] = &[
    "=TRIMRANGE(A1:D20) removes any all-blank rows or columns at the edges.",
];

static ARGS_TRUE: &[FnArg] = &[
];
static EXAMPLES_TRUE: &[&str] = &[
    "=NORM.DIST(75, 70, 10, TRUE) returns the cumulative probability.",
];

static ARGS_TRUNC: &[FnArg] = &[
    FnArg { name: "number", ty: "number", desc: "Value to truncate toward zero", optional: false },
    FnArg { name: "num_digits", ty: "integer", desc: "Decimal places to keep; defaults to 0 (integer result)", optional: true },
];
static EXAMPLES_TRUNC: &[&str] = &[
    "=TRUNC(4.9) returns 4; =TRUNC(-4.9) returns -4.",
];

static ARGS_TTEST: &[FnArg] = &[
    FnArg { name: "array1", ty: "number_or_range", desc: "First dataset", optional: false },
    FnArg { name: "array2", ty: "number_or_range", desc: "Second dataset", optional: false },
    FnArg { name: "tails", ty: "integer", desc: "1 for one-tailed; 2 for two-tailed", optional: false },
    FnArg { name: "type", ty: "integer", desc: "1=paired, 2=two-sample equal variance, 3=two-sample unequal variance", optional: false },
];
static EXAMPLES_TTEST: &[&str] = &[
    "=TTEST(A2:A10, B2:B10, 2, 1) is equivalent to =T.TEST(A2:A10, B2:B10, 2, 1).",
];

static ARGS_TYPE: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Expression whose type code to return: 1=number, 2=text, 4=logical, 8=formula, 16=error, 64=array", optional: false },
];
static EXAMPLES_TYPE: &[&str] = &[
    "=TYPE(\"hello\") returns 2; =TYPE(3.14) returns 1.",
];

static ARGS_UNICHAR: &[FnArg] = &[
    FnArg { name: "number", ty: "integer", desc: "Unicode code point to convert to its character", optional: false },
];
static EXAMPLES_UNICHAR: &[&str] = &[
    "=UNICHAR(9829) returns \"♥\".",
];

static ARGS_UNICODE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String whose first character's Unicode code point you want", optional: false },
];
static EXAMPLES_UNICODE: &[&str] = &[
    "=UNICODE(\"A\") returns 65; =UNICODE(\"♥\") returns 9829.",
];

static ARGS_UNIQUE: &[FnArg] = &[
    FnArg { name: "array", ty: "array", desc: "Array or range to deduplicate", optional: false },
    FnArg { name: "by_col", ty: "logical", desc: "TRUE to return unique columns; FALSE for unique rows (default)", optional: true },
    FnArg { name: "...", ty: "logical", desc: "TRUE to return only values that appear exactly once; FALSE returns all distinct values (default)", optional: false },
];
static EXAMPLES_UNIQUE: &[&str] = &[
    "=UNIQUE(A2:A100) spills the distinct values found in column A.",
];

static ARGS_UPPER: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "String to convert to uppercase", optional: false },
];
static EXAMPLES_UPPER: &[&str] = &[
    "=UPPER(\"hello world\") returns \"HELLO WORLD\".",
];

static ARGS_VALUE: &[FnArg] = &[
    FnArg { name: "text", ty: "text", desc: "Number, date, or time stored as a text string", optional: false },
];
static EXAMPLES_VALUE: &[&str] = &[
    "=VALUE(\"1,234.56\") returns 1234.56.",
];

static ARGS_VALUETOTEXT: &[FnArg] = &[
    FnArg { name: "value", ty: "any", desc: "Value to convert to a text representation", optional: false },
    FnArg { name: "format", ty: "integer", desc: "0=concise format (default), 1=strict format with quotes and delimiters", optional: true },
];
static EXAMPLES_VALUETOTEXT: &[&str] = &[
    "=VALUETOTEXT(TRUE, 0) returns \"TRUE\".",
];

static ARGS_VAR: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treated as a sample)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VAR: &[&str] = &[
    "=VAR(A2:A20) is equivalent to =VAR.S(A2:A20).",
];

static ARGS_VAR_P: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treats data as the whole population)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VAR_P: &[&str] = &[
    "=VAR.P(A2:A100).",
];

static ARGS_VAR_S: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treats data as a sample)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VAR_S: &[&str] = &[
    "=VAR.S(A2:A20).",
];

static ARGS_VARA: &[FnArg] = &[
    FnArg { name: "number1", ty: "any", desc: "First value or range; text and FALSE count as 0, TRUE as 1 (sample variance)", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VARA: &[&str] = &[
    "=VARA(A2:A20).",
];

static ARGS_VARP: &[FnArg] = &[
    FnArg { name: "number1", ty: "number_or_range", desc: "First value or range (treated as the whole population)", optional: false },
    FnArg { name: "...", ty: "number_or_range", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VARP: &[&str] = &[
    "=VARP(A2:A20) is equivalent to =VAR.P(A2:A20).",
];

static ARGS_VARPA: &[FnArg] = &[
    FnArg { name: "number1", ty: "any", desc: "First value or range; text and FALSE count as 0, TRUE as 1 (population variance)", optional: false },
    FnArg { name: "...", ty: "any", desc: "Additional values or ranges", optional: false },
];
static EXAMPLES_VARPA: &[&str] = &[
    "=VARPA(A2:A100).",
];

static ARGS_VDB: &[FnArg] = &[
    FnArg { name: "cost", ty: "number", desc: "Initial cost of the asset", optional: false },
    FnArg { name: "salvage", ty: "number", desc: "Residual value at end of useful life", optional: false },
    FnArg { name: "life", ty: "number", desc: "Number of periods in the asset's useful life", optional: false },
    FnArg { name: "start_period", ty: "number", desc: "First period to depreciate, in units of life", optional: false },
    FnArg { name: "end_period", ty: "number", desc: "Last period to depreciate, in units of life", optional: false },
    FnArg { name: "factor", ty: "number", desc: "Depreciation rate multiplier; defaults to 2 for double-declining balance", optional: true },
    FnArg { name: "no_switch", ty: "logical", desc: "TRUE keeps declining balance throughout; FALSE (default) switches to straight line once that gives more", optional: true },
];
static EXAMPLES_VDB: &[&str] = &[
    "=VDB(10000, 1000, 10, 0, 0.5) returns the depreciation for the first half of year one.",
];

static ARGS_VLOOKUP: &[FnArg] = &[
    FnArg { name: "lookup_value", ty: "any", desc: "Value to search for in the first column of the table", optional: false },
    FnArg { name: "table_array", ty: "range", desc: "Table to search", optional: false },
    FnArg { name: "column_index_num", ty: "integer", desc: "1-based column number within the table to return a value from", optional: false },
    FnArg { name: "range_lookup", ty: "logical", desc: "TRUE for approximate match (first column must be sorted ascending); FALSE for exact match", optional: false },
];
static EXAMPLES_VLOOKUP: &[&str] = &[
    "=VLOOKUP(A2, PriceTable, 3, FALSE) returns the value from column 3 of PriceTable where column 1 matches A2.",
];

static ARGS_VSTACK: &[FnArg] = &[
    FnArg { name: "array1", ty: "array", desc: "First array", optional: false },
    FnArg { name: "...", ty: "array", desc: "Additional arrays to stack below, matched by column count", optional: false },
];
static EXAMPLES_VSTACK: &[&str] = &[
    "=VSTACK(A1:C10, A12:C20) stacks two tables into one continuous block.",
];

static ARGS_WEEKDAY: &[FnArg] = &[
    FnArg { name: "serial_number", ty: "date", desc: "Date value whose day-of-week number you want", optional: false },
    FnArg { name: "return_type", ty: "integer", desc: "Controls which day is 1: 1=Sun-Sat, 2=Mon-Sun, 3=Mon-Sun starting from 0, and others", optional: true },
];
static EXAMPLES_WEEKDAY: &[&str] = &[
    "=WEEKDAY(A2, 2) returns 1 for Monday and 7 for Sunday.",
];

static ARGS_WEEKNUM: &[FnArg] = &[
    FnArg { name: "serial_num", ty: "date", desc: "Date whose week number you want", optional: false },
    FnArg { name: "return_type", ty: "integer", desc: "Day the week starts on: 1=Sunday (default), 2=Monday, 21=ISO Monday", optional: true },
];
static EXAMPLES_WEEKNUM: &[&str] = &[
    "=WEEKNUM(A2) returns the calendar week number for the date in A2.",
];

static ARGS_WEIBULL: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Value to evaluate", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for cumulative distribution; FALSE for probability density", optional: false },
];
static EXAMPLES_WEIBULL: &[&str] = &[
    "=WEIBULL(105, 20, 100, TRUE) is equivalent to =WEIBULL.DIST(105, 20, 100, TRUE).",
];

static ARGS_WEIBULL_DIST: &[FnArg] = &[
    FnArg { name: "x", ty: "number", desc: "Non-negative value to evaluate", optional: false },
    FnArg { name: "alpha", ty: "number", desc: "Shape parameter (must be positive)", optional: false },
    FnArg { name: "beta", ty: "number", desc: "Scale parameter (must be positive)", optional: false },
    FnArg { name: "cumulative", ty: "logical", desc: "TRUE for the cumulative distribution; FALSE for the probability density", optional: false },
];
static EXAMPLES_WEIBULL_DIST: &[&str] = &[
    "=WEIBULL.DIST(100, 1.5, 200, TRUE) returns the probability that a component fails by time 100.",
];

static ARGS_WORKDAY: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Starting date", optional: false },
    FnArg { name: "days", ty: "integer", desc: "Working days to advance; negative moves backward", optional: false },
    FnArg { name: "holidays", ty: "range", desc: "Optional list of additional non-working dates to skip", optional: true },
];
static EXAMPLES_WORKDAY: &[&str] = &[
    "=WORKDAY(A2, 10, Holidays) returns the date 10 business days after A2.",
];

static ARGS_WORKDAY_INTL: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Starting date", optional: false },
    FnArg { name: "days", ty: "integer", desc: "Working days to advance; negative moves backward", optional: false },
    FnArg { name: "weekend", ty: "any", desc: "Weekend number code or 7-character day mask; defaults to Saturday and Sunday", optional: true },
    FnArg { name: "holidays", ty: "range", desc: "Optional list of additional non-working dates to skip", optional: true },
];
static EXAMPLES_WORKDAY_INTL: &[&str] = &[
    "=WORKDAY.INTL(A2, 10, 7, Holidays) treats Friday and Saturday as the weekend.",
];

static ARGS_WRAPCOLS: &[FnArg] = &[
    FnArg { name: "vector", ty: "range", desc: "Single-row or single-column source data", optional: false },
    FnArg { name: "wrap_count", ty: "integer", desc: "Maximum number of items per column", optional: false },
    FnArg { name: "...", ty: "any", desc: "Value to pad incomplete columns with; defaults to #N/A", optional: false },
];
static EXAMPLES_WRAPCOLS: &[&str] = &[
    "=WRAPCOLS(A1:A12, 4) creates three columns of four items each.",
];

static ARGS_WRAPROWS: &[FnArg] = &[
    FnArg { name: "vector", ty: "range", desc: "Single-row or single-column source data", optional: false },
    FnArg { name: "wrap_count", ty: "integer", desc: "Maximum number of items per row", optional: false },
    FnArg { name: "...", ty: "any", desc: "Value to pad incomplete rows with; defaults to #N/A", optional: false },
];
static EXAMPLES_WRAPROWS: &[&str] = &[
    "=WRAPROWS(A1:A12, 4) creates three rows of four items each.",
];

static ARGS_XIRR: &[FnArg] = &[
    FnArg { name: "values", ty: "range", desc: "Cash flow amounts; must include at least one negative and one positive value", optional: false },
    FnArg { name: "dates", ty: "range", desc: "Corresponding dates for each cash flow, in any order", optional: false },
    FnArg { name: "guess", ty: "number", desc: "Initial rate estimate; defaults to 0.1", optional: true },
];
static EXAMPLES_XIRR: &[&str] = &[
    "=XIRR(values, dates) returns the annualized IRR.",
];

static ARGS_XLOOKUP: &[FnArg] = &[
    FnArg { name: "lookup", ty: "any", desc: "Value to search for", optional: false },
    FnArg { name: "lookup_array", ty: "range", desc: "Single-row or single-column range to search", optional: false },
    FnArg { name: "return_array", ty: "range", desc: "Range of the same size to return a value from", optional: false },
    FnArg { name: "if_not_found", ty: "any", desc: "Value to return when no match is found; omitting returns #N/A", optional: true },
    FnArg { name: "match_mode", ty: "integer", desc: "0=exact (default), -1=exact or next smaller, 1=exact or next larger, 2=wildcard", optional: true },
    FnArg { name: "...", ty: "integer", desc: "Search mode: 1=first to last (default), -1=last to first, 2=binary ascending, -2=binary descending", optional: false },
];
static EXAMPLES_XLOOKUP: &[&str] = &[
    "=XLOOKUP(A2, B2:B100, C2:D100, \"Not found\") returns two columns of results where B matches A2.",
];

static ARGS_XMATCH: &[FnArg] = &[
    FnArg { name: "lookup_value", ty: "any", desc: "Value to find", optional: false },
    FnArg { name: "lookup_array", ty: "range", desc: "Single-row or single-column range to search", optional: false },
    FnArg { name: "match_mode", ty: "integer", desc: "0=exact (default), -1=exact or next smaller, 1=exact or next larger, 2=wildcard", optional: true },
    FnArg { name: "...", ty: "integer", desc: "Search mode: 1=first to last (default), -1=last to first, 2=binary ascending, -2=binary descending", optional: false },
];
static EXAMPLES_XMATCH: &[&str] = &[
    "=XMATCH(A2, B2:B100, 0, -1) finds the last exact match position.",
];

static ARGS_XNPV: &[FnArg] = &[
    FnArg { name: "rate", ty: "number", desc: "Discount rate per year", optional: false },
    FnArg { name: "values", ty: "range", desc: "Cash flow amounts", optional: false },
    FnArg { name: "dates", ty: "range", desc: "Corresponding dates for each cash flow", optional: true },
];
static EXAMPLES_XNPV: &[&str] = &[
    "=XNPV(rate, values, dates).",
];

static ARGS_XOR: &[FnArg] = &[
    FnArg { name: "logical1", ty: "logical", desc: "First condition to evaluate", optional: false },
    FnArg { name: "...", ty: "logical", desc: "Additional conditions; returns TRUE if an odd number of them are TRUE", optional: false },
];
static EXAMPLES_XOR: &[&str] = &[
    "=XOR(ISBLANK(A2), ISBLANK(B2)) returns TRUE when exactly one date is missing.",
];

static ARGS_YEAR: &[FnArg] = &[
    FnArg { name: "date", ty: "date", desc: "Date value from which to extract the four-digit year", optional: false },
];
static EXAMPLES_YEAR: &[&str] = &[
    "=YEAR(A2) returns 2025 for any date in that year.",
];

static ARGS_YEARFRAC: &[FnArg] = &[
    FnArg { name: "start_date", ty: "date", desc: "Start of the period", optional: false },
    FnArg { name: "end_date", ty: "date", desc: "End of the period", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention: 0=US 30/360 (default), 1=actual/actual, 2=actual/360, 3=actual/365, 4=European 30/360", optional: true },
];
static EXAMPLES_YEARFRAC: &[&str] = &[
    "=YEARFRAC(A2, B2, 1) returns the actual fraction of a year between the two dates.",
];

static ARGS_YIELD: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "frequency", ty: "integer", desc: "Coupon payments per year: 1=annual, 2=semiannual, 4=quarterly", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_YIELD: &[&str] = &[
    "=YIELD(A2, B2, 0.05, 98, 100, 2, 0) returns the yield of a semiannual bond bought below par.",
];

static ARGS_YIELDDISC: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date of the security", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date of the security", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "redemption", ty: "number", desc: "Redemption value per $100 face value", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_YIELDDISC: &[&str] = &[
    "=YIELDDISC(A2, B2, 97, 100, 0) returns the annual yield for a T-bill priced at 97.",
];

static ARGS_YIELDMAT: &[FnArg] = &[
    FnArg { name: "settlement", ty: "date", desc: "Settlement date", optional: false },
    FnArg { name: "maturity", ty: "date", desc: "Maturity date", optional: false },
    FnArg { name: "issue", ty: "date", desc: "Issue date", optional: false },
    FnArg { name: "rate", ty: "number", desc: "Annual coupon rate as a decimal", optional: false },
    FnArg { name: "pr", ty: "number", desc: "Price per $100 face value", optional: false },
    FnArg { name: "basis", ty: "integer", desc: "Day-count convention (0=US 30/360 default)", optional: true },
];
static EXAMPLES_YIELDMAT: &[&str] = &[
    "=YIELDMAT(A2, B2, C2, 0.05, 99, 0) returns the yield of a maturity-interest bond priced at 99.",
];

static ARGS_Z_TEST: &[FnArg] = &[
    FnArg { name: "array", ty: "range", desc: "The data set to test the value against", optional: false },
    FnArg { name: "x", ty: "number", desc: "Hypothesized population mean to test", optional: false },
    FnArg { name: "sigma", ty: "number", desc: "Known population standard deviation; if omitted, the sample standard deviation is used", optional: true },
];
static EXAMPLES_Z_TEST: &[&str] = &[
    "=Z.TEST(A2:A30, 50, 10) tests the sample against a hypothesized mean of 50 with standard deviation 10.",
];

static ARGS_ZTEST: &[FnArg] = &[
    FnArg { name: "array", ty: "number_or_range", desc: "Data values", optional: false },
    FnArg { name: "x", ty: "number", desc: "Value to test against", optional: false },
    FnArg { name: "sigma", ty: "number", desc: "Population standard deviation; if omitted, the sample standard deviation is used", optional: true },
];
static EXAMPLES_ZTEST: &[&str] = &[
    "=ZTEST(A2:A20, 4) is equivalent to =Z.TEST(A2:A20, 4).",
];

/// Catalogue of built-in functions, sorted by upper-case name.
pub static FUNCTIONS: &[FnInfo] = &[
    FnInfo { name: "ABS", category: 8, description: "Returns the absolute value of a number, making negatives positive while leaving positives unchanged. Use it whenever the sign doesn't matter and you only care about magnitude - error distances, deviations, or the difference between two values regardless of direction.", args: ARGS_ABS, examples: EXAMPLES_ABS },
    FnInfo { name: "ACCRINT", category: 4, description: "Returns the accrued interest for a security that pays periodic interest. Use it when pricing bonds or other fixed-income instruments to determine how much interest has accumulated since the last coupon payment.", args: ARGS_ACCRINT, examples: EXAMPLES_ACCRINT },
    FnInfo { name: "ACCRINTM", category: 4, description: "Returns the accrued interest on a security that pays interest at maturity rather than periodically. Use it when pricing zero-coupon or discount instruments where interest accumulates and is paid in full at the end.", args: ARGS_ACCRINTM, examples: EXAMPLES_ACCRINTM },
    FnInfo { name: "ACOS", category: 8, description: "Returns the arccosine (inverse cosine) of a number, in radians. Use it in geometry and trigonometry when you know the cosine of an angle and need to find the angle itself.", args: ARGS_ACOS, examples: EXAMPLES_ACOS },
    FnInfo { name: "ACOSH", category: 8, description: "Returns the inverse hyperbolic cosine of a number. Used in advanced mathematics and physics for problems involving hyperbolic geometry or special functions.", args: ARGS_ACOSH, examples: EXAMPLES_ACOSH },
    FnInfo { name: "ACOT", category: 8, description: "Returns the inverse cotangent of a number, in radians. A specialized trigonometric function used in surveying and engineering calculations.", args: ARGS_ACOT, examples: EXAMPLES_ACOT },
    FnInfo { name: "ACOTH", category: 8, description: "Returns the inverse hyperbolic cotangent of a number. Appears in advanced mathematical and physical analysis.", args: ARGS_ACOTH, examples: EXAMPLES_ACOTH },
    FnInfo { name: "ADDRESS", category: 7, description: "Returns a cell address as a text string given a row number and column number. Use it to build dynamic cell references you can then pass to INDIRECT - for instance, constructing a reference from a formula-driven row and column.", args: ARGS_ADDRESS, examples: EXAMPLES_ADDRESS },
    FnInfo { name: "AMORDEGRC", category: 4, description: "Returns the depreciation of an asset for one accounting period under the French declining-balance system, prorating the first period when the asset is bought part way through it. It works like AMORLINC but applies a coefficient set by the asset's life, so depreciation is heavier in the early periods.", args: ARGS_AMORDEGRC, examples: EXAMPLES_AMORDEGRC },
    FnInfo { name: "AMORLINC", category: 4, description: "Returns the depreciation of an asset for one accounting period under the French straight-line system, prorating the first period when the asset is bought part way through it. Each full period writes off the same amount, unlike AMORDEGRC which front-loads it.", args: ARGS_AMORLINC, examples: EXAMPLES_AMORLINC },
    FnInfo { name: "AND", category: 6, description: "Returns TRUE if all of its arguments evaluate to TRUE, FALSE if any is FALSE. Use it to combine multiple conditions in an IF formula - for example, flagging rows where both a sales target and a margin target are met.", args: ARGS_AND, examples: EXAMPLES_AND },
    FnInfo { name: "ARABIC", category: 8, description: "Converts a Roman numeral text string to a regular number. Use it when historical or legacy data uses Roman numerals and you need to perform arithmetic on the values.", args: ARGS_ARABIC, examples: EXAMPLES_ARABIC },
    FnInfo { name: "AREAS", category: 7, description: "Returns the number of separate areas (contiguous ranges) in a reference. In IronCalc we always return 1 as we do not support multi-area selections.", args: ARGS_AREAS, examples: EXAMPLES_AREAS },
    FnInfo { name: "ARRAYTOTEXT", category: 10, description: "Converts an array or range to a text string, either in a concise display format or a strict parseable format. Use it when you want to show the contents of a spilled array as a single readable cell entry.", args: ARGS_ARRAYTOTEXT, examples: EXAMPLES_ARRAYTOTEXT },
    FnInfo { name: "ASC", category: 10, description: "Converts full-width (double-byte) characters to half-width (single-byte) equivalents in East Asian text. Use it to normalize text that may contain full-width characters entered via Japanese or Chinese input.", args: ARGS_ASC, examples: EXAMPLES_ASC },
    FnInfo { name: "ASIN", category: 8, description: "Returns the arcsine (inverse sine) of a number, in radians. Use it in geometry when you know the sine of an angle and need the angle itself.", args: ARGS_ASIN, examples: EXAMPLES_ASIN },
    FnInfo { name: "ASINH", category: 8, description: "Returns the inverse hyperbolic sine of a number. Used in engineering and advanced mathematics where hyperbolic functions arise.", args: ARGS_ASINH, examples: EXAMPLES_ASINH },
    FnInfo { name: "ATAN", category: 8, description: "Returns the arctangent (inverse tangent) of a number in radians, in the range −π/2 to π/2. Use it to find an angle from a slope or ratio when the quadrant doesn't matter.", args: ARGS_ATAN, examples: EXAMPLES_ATAN },
    FnInfo { name: "ATAN2", category: 8, description: "Returns the arctangent of a point defined by x and y coordinates in radians, correctly handling all four quadrants. Use it when you have x and y components and need the direction angle of a vector.", args: ARGS_ATAN2, examples: EXAMPLES_ATAN2 },
    FnInfo { name: "ATANH", category: 8, description: "Returns the inverse hyperbolic tangent of a number. Used in advanced statistics (the Fisher z-transformation) and mathematics.", args: ARGS_ATANH, examples: EXAMPLES_ATANH },
    FnInfo { name: "AVEDEV", category: 9, description: "Returns the average of the absolute deviations of data points from their mean - a simple, intuitive measure of spread. Use it to communicate variability to an audience that finds standard deviation abstract.", args: ARGS_AVEDEV, examples: EXAMPLES_AVEDEV },
    FnInfo { name: "AVERAGE", category: 9, description: "Returns the arithmetic mean of a set of numbers.", args: ARGS_AVERAGE, examples: EXAMPLES_AVERAGE },
    FnInfo { name: "AVERAGEA", category: 9, description: "Like AVERAGE, but includes text (counted as 0) and logical values (TRUE=1, FALSE=0) in the calculation.", args: ARGS_AVERAGEA, examples: EXAMPLES_AVERAGEA },
    FnInfo { name: "AVERAGEIF", category: 9, description: "Returns the average of cells that meet a single condition. Use it to find the mean for a specific category - for example, the average sale amount for a particular product.", args: ARGS_AVERAGEIF, examples: EXAMPLES_AVERAGEIF },
    FnInfo { name: "AVERAGEIFS", category: 9, description: "Returns the average of cells that meet multiple conditions simultaneously. The multi-condition version of AVERAGEIF - use it when you need to average a filtered subset with two or more criteria.", args: ARGS_AVERAGEIFS, examples: EXAMPLES_AVERAGEIFS },
    FnInfo { name: "BASE", category: 8, description: "Converts a number to a text string representation in any base (radix) from 2 to 36. Use it as a general-purpose base converter - handy for bases not covered by DEC2BIN or DEC2HEX.", args: ARGS_BASE, examples: EXAMPLES_BASE },
    FnInfo { name: "BESSELI", category: 3, description: "Returns the modified Bessel function of the first kind, Iₙ(x). Use it in science and engineering for problems involving heat conduction, signal processing, or cylindrical wave patterns.", args: ARGS_BESSELI, examples: EXAMPLES_BESSELI },
    FnInfo { name: "BESSELJ", category: 3, description: "Returns the Bessel function of the first kind, Jₙ(x). Used in physics and engineering - particularly for vibrating membranes, antenna design, and acoustics.", args: ARGS_BESSELJ, examples: EXAMPLES_BESSELJ },
    FnInfo { name: "BESSELK", category: 3, description: "Returns the modified Bessel function of the second kind, Kₙ(x). Appears in engineering problems involving heat flow and diffusion in cylindrical geometries.", args: ARGS_BESSELK, examples: EXAMPLES_BESSELK },
    FnInfo { name: "BESSELY", category: 3, description: "Returns the Bessel function of the second kind (Neumann function), Yₙ(x). Used alongside BESSELJ in wave and vibration problems where a second independent solution is required.", args: ARGS_BESSELY, examples: EXAMPLES_BESSELY },
    FnInfo { name: "BETA.DIST", category: 9, description: "Returns the beta distribution probability - either the cumulative probability (CDF) or the probability density (PDF) at a given value. Use it in project management and Bayesian statistics to model probabilities constrained between 0 and 1.", args: ARGS_BETA_DIST, examples: EXAMPLES_BETA_DIST },
    FnInfo { name: "BETA.INV", category: 9, description: "Returns the inverse of the beta cumulative distribution - the value at which the CDF reaches a given probability. Use it to find percentile values of a beta-distributed variable.", args: ARGS_BETA_INV, examples: EXAMPLES_BETA_INV },
    FnInfo { name: "BETADIST", category: 11, description: "Compatibility name for BETA.DIST (cumulative form). Kept for compatibility with Excel 2007 and earlier workbooks. Prefer BETA.DIST in new formulas.", args: ARGS_BETADIST, examples: EXAMPLES_BETADIST },
    FnInfo { name: "BETAINV", category: 11, description: "Compatibility name for BETA.INV. Kept for compatibility with Excel 2007 and earlier workbooks. Prefer BETA.INV in new formulas.", args: ARGS_BETAINV, examples: EXAMPLES_BETAINV },
    FnInfo { name: "BIN2DEC", category: 3, description: "Converts a binary number (base 2) to its decimal equivalent. Use it when working with digital logic, bitwise operations, or any data that arrives in binary format.", args: ARGS_BIN2DEC, examples: EXAMPLES_BIN2DEC },
    FnInfo { name: "BIN2HEX", category: 3, description: "Converts a binary number to hexadecimal. Use it when you need to move between binary and hex - common in programming and hardware documentation.", args: ARGS_BIN2HEX, examples: EXAMPLES_BIN2HEX },
    FnInfo { name: "BIN2OCT", category: 3, description: "Converts a binary number to octal (base 8). Useful in computing contexts where octal notation is used, such as Unix file permissions.", args: ARGS_BIN2OCT, examples: EXAMPLES_BIN2OCT },
    FnInfo { name: "BINOM.DIST", category: 9, description: "Returns the binomial distribution probability for exactly k successes in n independent trials. Use it for quality control, survey analysis, and any yes/no experiment - for instance, the probability of exactly 3 heads in 10 coin flips.", args: ARGS_BINOM_DIST, examples: EXAMPLES_BINOM_DIST },
    FnInfo { name: "BINOM.DIST.RANGE", category: 9, description: "Returns the probability that the number of successes in a binomial trial falls within a specified range. Use it when you want \"between k₁ and k₂ successes\" rather than an exact count.", args: ARGS_BINOM_DIST_RANGE, examples: EXAMPLES_BINOM_DIST_RANGE },
    FnInfo { name: "BINOM.INV", category: 9, description: "Returns the smallest number of successes such that the cumulative binomial probability reaches at least a given value. Use it to find the threshold count for a given confidence level in quality or acceptance sampling.", args: ARGS_BINOM_INV, examples: EXAMPLES_BINOM_INV },
    FnInfo { name: "BINOMDIST", category: 11, description: "Compatibility name for BINOM.DIST. Kept for compatibility with Excel 2007 and earlier workbooks. Prefer BINOM.DIST in new formulas.", args: ARGS_BINOMDIST, examples: EXAMPLES_BINOMDIST },
    FnInfo { name: "BITAND", category: 3, description: "Returns a bitwise AND of two numbers - the result has a 1 bit only where both inputs have a 1 bit. Use it for flag testing, permission masking, or any low-level binary calculation.", args: ARGS_BITAND, examples: EXAMPLES_BITAND },
    FnInfo { name: "BITLSHIFT", category: 3, description: "Shifts a number's binary representation left by a given number of bits, multiplying by 2 for each shift. Use it for bit manipulation in data encoding or protocol analysis.", args: ARGS_BITLSHIFT, examples: EXAMPLES_BITLSHIFT },
    FnInfo { name: "BITOR", category: 3, description: "Returns a bitwise OR of two numbers - the result has a 1 bit wherever either input has a 1. Use it to combine bit flags or to set specific bits in a value.", args: ARGS_BITOR, examples: EXAMPLES_BITOR },
    FnInfo { name: "BITRSHIFT", category: 3, description: "Shifts a number's bits right by a given count, dividing by 2 for each shift. Use it to extract the upper bits of a value or to reverse a left shift.", args: ARGS_BITRSHIFT, examples: EXAMPLES_BITRSHIFT },
    FnInfo { name: "BITXOR", category: 3, description: "Returns a bitwise XOR (exclusive OR) of two numbers - the result has a 1 bit where the inputs differ. Use it for checksum calculations or to toggle specific bits.", args: ARGS_BITXOR, examples: EXAMPLES_BITXOR },
    FnInfo { name: "BYCOL", category: 6, description: "Applies a LAMBDA or built-in function to each column of an array and returns one result per column. Use it to compute column-wise summaries - like summing or averaging each column of a data block - without writing separate formulas for each column.", args: ARGS_BYCOL, examples: EXAMPLES_BYCOL },
    FnInfo { name: "BYROW", category: 6, description: "Applies a LAMBDA or built-in function to each row of an array and returns one result per row. Use it to compute row-wise summaries - for instance, the maximum value in each row of a multi-column dataset.", args: ARGS_BYROW, examples: EXAMPLES_BYROW },
    FnInfo { name: "CEILING", category: 8, description: "Rounds a number up to the nearest multiple of a significance value. Use it when you need to round up to a specific increment - for example, always rounding prices up to the nearest $0.05 or time up to the next 15 minutes.", args: ARGS_CEILING, examples: EXAMPLES_CEILING },
    FnInfo { name: "CEILING.MATH", category: 8, description: "Rounds a number up to the nearest multiple of significance, with a mode argument that controls how negative numbers are handled. Use it when you need consistent rounding for both positive and negative values.", args: ARGS_CEILING_MATH, examples: EXAMPLES_CEILING_MATH },
    FnInfo { name: "CEILING.PRECISE", category: 8, description: "Rounds a number up toward positive infinity to the nearest multiple of significance, regardless of sign. Use it when you always want to round toward positive infinity for both positive and negative numbers.", args: ARGS_CEILING_PRECISE, examples: EXAMPLES_CEILING_PRECISE },
    FnInfo { name: "CELL", category: 5, description: "Returns information about a cell's formatting, location, or contents - such as its address, column width, or format code. Use it for dynamic reporting where you need to inspect cell metadata rather than its value.", args: ARGS_CELL, examples: EXAMPLES_CELL },
    FnInfo { name: "CHAR", category: 10, description: "Returns the character corresponding to a given character code (ASCII or Unicode). Use it to insert special characters - a line break (CHAR(10)), a tab (CHAR(9)), or any character that can't be typed directly - into text formulas.", args: ARGS_CHAR, examples: EXAMPLES_CHAR },
    FnInfo { name: "CHIDIST", category: 11, description: "Compatibility name for CHISQ.DIST.RT (right-tail chi-squared distribution). Prefer CHISQ.DIST.RT in new formulas.", args: ARGS_CHIDIST, examples: EXAMPLES_CHIDIST },
    FnInfo { name: "CHIINV", category: 11, description: "Compatibility name for CHISQ.INV.RT. Prefer CHISQ.INV.RT in new formulas.", args: ARGS_CHIINV, examples: EXAMPLES_CHIINV },
    FnInfo { name: "CHISQ.DIST", category: 9, description: "Returns the chi-squared distribution probability (left-tailed CDF or PDF). Use it in goodness-of-fit tests and tests of independence when analyzing categorical data.", args: ARGS_CHISQ_DIST, examples: EXAMPLES_CHISQ_DIST },
    FnInfo { name: "CHISQ.DIST.RT", category: 9, description: "Returns the right-tailed chi-squared distribution probability. Use it to find the p-value for a chi-squared test statistic - values close to 0 indicate statistical significance.", args: ARGS_CHISQ_DIST_RT, examples: EXAMPLES_CHISQ_DIST_RT },
    FnInfo { name: "CHISQ.INV", category: 9, description: "Returns the inverse of the left-tailed chi-squared distribution - the value at which the CDF equals a given probability. Use it to find percentile values or critical values for chi-squared tests.", args: ARGS_CHISQ_INV, examples: EXAMPLES_CHISQ_INV },
    FnInfo { name: "CHISQ.INV.RT", category: 9, description: "Returns the inverse of the right-tailed chi-squared distribution. Use it to find the critical value at a given significance level for a chi-squared test.", args: ARGS_CHISQ_INV_RT, examples: EXAMPLES_CHISQ_INV_RT },
    FnInfo { name: "CHISQ.TEST", category: 9, description: "Returns the p-value for a chi-squared test of independence between observed and expected frequencies. Use it to determine whether an association between two categorical variables is statistically significant.", args: ARGS_CHISQ_TEST, examples: EXAMPLES_CHISQ_TEST },
    FnInfo { name: "CHITEST", category: 11, description: "Compatibility name for CHISQ.TEST. Prefer CHISQ.TEST in new formulas.", args: ARGS_CHITEST, examples: EXAMPLES_CHITEST },
    FnInfo { name: "CHOOSE", category: 7, description: "Returns a value from a list based on an index number. Use it to map a numeric code to a corresponding label or value - like converting 1, 2, 3 into \"Low\", \"Medium\", \"High\" without nested IFs.", args: ARGS_CHOOSE, examples: EXAMPLES_CHOOSE },
    FnInfo { name: "CHOOSECOLS", category: 7, description: "Returns the specified columns from an array, in the order you list them. Use it to reorder or select a subset of columns from a table without writing multiple INDEX formulas.", args: ARGS_CHOOSECOLS, examples: EXAMPLES_CHOOSECOLS },
    FnInfo { name: "CHOOSEROWS", category: 7, description: "Returns the specified rows from an array. Use it to extract or reorder rows by position - for instance, to pull specific rows from a result set.", args: ARGS_CHOOSEROWS, examples: EXAMPLES_CHOOSEROWS },
    FnInfo { name: "CLEAN", category: 10, description: "Removes non-printable characters (the first 32 ASCII control characters) from a text string. Use it to scrub imported data that contains hidden control characters causing display or formula problems.", args: ARGS_CLEAN, examples: EXAMPLES_CLEAN },
    FnInfo { name: "CODE", category: 10, description: "Returns the numeric character code of the first character in a text string. The inverse of CHAR - use it to find the code for an unusual character so you can reference it with CHAR or identify unexpected characters in data.", args: ARGS_CODE, examples: EXAMPLES_CODE },
    FnInfo { name: "COLUMN", category: 7, description: "Returns the column number of a reference (or the current cell if no reference is given). Use it to generate column-position helpers, to build dynamic ranges, or in array formulas that need to know the column index.", args: ARGS_COLUMN, examples: EXAMPLES_COLUMN },
    FnInfo { name: "COLUMNS", category: 7, description: "Returns the number of columns in a range or array. Use it when you need to know the width of a dynamic range - for instance, to construct an offset or to validate array dimensions.", args: ARGS_COLUMNS, examples: EXAMPLES_COLUMNS },
    FnInfo { name: "COMBIN", category: 8, description: "Returns the number of combinations of n items taken k at a time, ignoring order. Use it in probability and statistics to count how many ways you can choose a subset from a larger group.", args: ARGS_COMBIN, examples: EXAMPLES_COMBIN },
    FnInfo { name: "COMBINA", category: 8, description: "Returns the number of combinations with repetition allowed (multiset coefficients). Use it when items can be chosen more than once - for instance, counting selections from a menu where items repeat.", args: ARGS_COMBINA, examples: EXAMPLES_COMBINA },
    FnInfo { name: "COMPLEX", category: 3, description: "Creates a complex number text string from real and imaginary parts in the form \"a+bi\". Use it as the starting point for complex-number calculations in engineering or signal analysis.", args: ARGS_COMPLEX, examples: EXAMPLES_COMPLEX },
    FnInfo { name: "CONCAT", category: 10, description: "Joins multiple text strings or ranges together into one string, with no separator between them. Use it to combine text from several cells - for instance, assembling a full name from first-name and last-name columns.", args: ARGS_CONCAT, examples: EXAMPLES_CONCAT },
    FnInfo { name: "CONCATENATE", category: 10, description: "Joins text strings together - an older function superseded by CONCAT. CONCAT is preferred because it also accepts ranges, while CONCATENATE requires individual cell references listed one by one.", args: ARGS_CONCATENATE, examples: EXAMPLES_CONCATENATE },
    FnInfo { name: "CONFIDENCE", category: 11, description: "Compatibility name for CONFIDENCE.NORM. Prefer CONFIDENCE.NORM in new formulas.", args: ARGS_CONFIDENCE, examples: EXAMPLES_CONFIDENCE },
    FnInfo { name: "CONFIDENCE.NORM", category: 9, description: "Returns the margin of error for a population mean using the normal distribution. Use it to build a confidence interval: the true mean is likely between AVERAGE ± CONFIDENCE.NORM.", args: ARGS_CONFIDENCE_NORM, examples: EXAMPLES_CONFIDENCE_NORM },
    FnInfo { name: "CONFIDENCE.T", category: 9, description: "Like CONFIDENCE.NORM but uses the Student's t-distribution, appropriate for small samples where the population standard deviation is unknown. Use it when your sample size is small (typically under 30).", args: ARGS_CONFIDENCE_T, examples: EXAMPLES_CONFIDENCE_T },
    FnInfo { name: "CONVERT", category: 3, description: "Converts a measurement from one unit to another - miles to kilometers, pounds to kilograms, inches to centimeters, and many more. Use it whenever you need to bridge different unit systems without hand-coding conversion factors.", args: ARGS_CONVERT, examples: EXAMPLES_CONVERT },
    FnInfo { name: "CORREL", category: 9, description: "Returns the Pearson correlation coefficient (r) between two datasets, ranging from −1 to 1. Use it to measure how strongly two variables move together - for instance, whether advertising spend correlates with sales.", args: ARGS_CORREL, examples: EXAMPLES_CORREL },
    FnInfo { name: "COS", category: 8, description: "Returns the cosine of an angle given in radians. Use it in geometry, physics, and engineering wherever the cosine function is needed.", args: ARGS_COS, examples: EXAMPLES_COS },
    FnInfo { name: "COSH", category: 8, description: "Returns the hyperbolic cosine of a number. Used in engineering and physics - for instance, in catenary curve calculations and heat transfer problems.", args: ARGS_COSH, examples: EXAMPLES_COSH },
    FnInfo { name: "COT", category: 8, description: "Returns the cotangent of an angle in radians (cosine divided by sine). A derived trigonometric function used in some geometry and physics applications.", args: ARGS_COT, examples: EXAMPLES_COT },
    FnInfo { name: "COTH", category: 8, description: "Returns the hyperbolic cotangent of a number. Appears in advanced mathematical and physical analysis.", args: ARGS_COTH, examples: EXAMPLES_COTH },
    FnInfo { name: "COUNT", category: 9, description: "Counts the number of cells that contain numeric values in a range. Use it to know how many valid data points you have before computing averages or to verify data completeness.", args: ARGS_COUNT, examples: EXAMPLES_COUNT },
    FnInfo { name: "COUNTA", category: 9, description: "Counts all non-empty cells in a range regardless of content type. Use it when your data includes text, numbers, and logical values and you want the total number of entries, not just numeric ones.", args: ARGS_COUNTA, examples: EXAMPLES_COUNTA },
    FnInfo { name: "COUNTBLANK", category: 9, description: "Counts the empty cells in a range. Use it to find missing data - a high COUNTBLANK on a critical column signals incomplete records that need attention.", args: ARGS_COUNTBLANK, examples: EXAMPLES_COUNTBLANK },
    FnInfo { name: "COUNTIF", category: 9, description: "Counts cells in a range that meet a single condition. Use it to tally how many records match a criterion - how many sales are in the West region, how many scores exceed 90, etc.", args: ARGS_COUNTIF, examples: EXAMPLES_COUNTIF },
    FnInfo { name: "COUNTIFS", category: 9, description: "Counts cells that meet multiple conditions simultaneously. Use it when you need to count records matching two or more filters at once.", args: ARGS_COUNTIFS, examples: EXAMPLES_COUNTIFS },
    FnInfo { name: "COUPDAYBS", category: 4, description: "Returns the number of days from the start of the current coupon period to the settlement date. This is the span the seller has already earned interest over, so it drives the accrued interest a buyer must pay on top of the price.", args: ARGS_COUPDAYBS, examples: EXAMPLES_COUPDAYBS },
    FnInfo { name: "COUPDAYS", category: 4, description: "Returns the total number of days in the coupon period that contains the settlement date. It is the denominator when working out what fraction of a coupon has accrued, so COUPDAYBS divided by COUPDAYS gives the share the seller has earned.", args: ARGS_COUPDAYS, examples: EXAMPLES_COUPDAYS },
    FnInfo { name: "COUPDAYSNC", category: 4, description: "Returns the number of days from the settlement date to the next coupon date. It tells a buyer how long they must wait for the first interest payment, and completes the coupon period alongside COUPDAYBS.", args: ARGS_COUPDAYSNC, examples: EXAMPLES_COUPDAYSNC },
    FnInfo { name: "COUPNCD", category: 4, description: "Returns the first coupon date falling after the settlement date, counting back from maturity at the given frequency. The result is a serial number, so format the cell as a date to read it.", args: ARGS_COUPNCD, examples: EXAMPLES_COUPNCD },
    FnInfo { name: "COUPNUM", category: 4, description: "Returns how many coupon payments are still due between settlement and maturity, counting the next one and rounding up to a whole coupon. Use it to size a bond's remaining cash flows.", args: ARGS_COUPNUM, examples: EXAMPLES_COUPNUM },
    FnInfo { name: "COUPPCD", category: 4, description: "Returns the most recent coupon date at or before the settlement date, the point from which interest has been accruing to the seller. The result is a serial number, so format the cell as a date to read it.", args: ARGS_COUPPCD, examples: EXAMPLES_COUPPCD },
    FnInfo { name: "COVAR", category: 11, description: "Compatibility name for COVARIANCE.P (population covariance). Prefer COVARIANCE.P in new formulas.", args: ARGS_COVAR, examples: EXAMPLES_COVAR },
    FnInfo { name: "COVARIANCE.P", category: 9, description: "Returns the population covariance of two datasets - a measure of how much they vary together. Use it in finance and statistics to quantify the relationship between two variables when you have the entire population.", args: ARGS_COVARIANCE_P, examples: EXAMPLES_COVARIANCE_P },
    FnInfo { name: "COVARIANCE.S", category: 9, description: "Returns the sample covariance, dividing by n−1 instead of n - appropriate when your data is a sample rather than the full population. Use it alongside CORREL or as a building block for more advanced statistical analysis.", args: ARGS_COVARIANCE_S, examples: EXAMPLES_COVARIANCE_S },
    FnInfo { name: "CRITBINOM", category: 11, description: "Compatibility name for BINOM.INV. Returns the smallest value for which the cumulative binomial distribution is greater than or equal to alpha. Prefer BINOM.INV in new formulas.", args: ARGS_CRITBINOM, examples: EXAMPLES_CRITBINOM },
    FnInfo { name: "CSC", category: 8, description: "Returns the cosecant of an angle in radians (1 divided by sine). Used in trigonometry where the reciprocal of sine is needed.", args: ARGS_CSC, examples: EXAMPLES_CSC },
    FnInfo { name: "CSCH", category: 8, description: "Returns the hyperbolic cosecant of a number. Appears in advanced mathematics and physics.", args: ARGS_CSCH, examples: EXAMPLES_CSCH },
    FnInfo { name: "CUMIPMT", category: 4, description: "Returns the cumulative interest paid on a loan between two payment periods. Use it to find out how much total interest you paid during a specific part of a loan - for instance, during year two of a five-year mortgage.", args: ARGS_CUMIPMT, examples: EXAMPLES_CUMIPMT },
    FnInfo { name: "CUMPRINC", category: 4, description: "Returns the cumulative principal paid on a loan between two periods. Use it alongside CUMIPMT to understand what portion of your payments reduced the balance during a given window.", args: ARGS_CUMPRINC, examples: EXAMPLES_CUMPRINC },
    FnInfo { name: "DATE", category: 2, description: "Creates a proper date value from separate year, month, and day numbers. Use it when you need to assemble a date from components stored in different cells - for instance, building a due date from a year column, a month column, and a day column.", args: ARGS_DATE, examples: EXAMPLES_DATE },
    FnInfo { name: "DATEDIF", category: 2, description: "Calculates the difference between two dates in the unit you specify - years, months, or days. Use it most often to calculate someone's age in complete years, or the number of complete months between two events.", args: ARGS_DATEDIF, examples: EXAMPLES_DATEDIF },
    FnInfo { name: "DATEVALUE", category: 2, description: "Converts a date stored as text (such as \"January 15, 2025\") into a numeric date serial that Excel can sort and calculate with. Use it when importing data where dates arrived as text strings.", args: ARGS_DATEVALUE, examples: EXAMPLES_DATEVALUE },
    FnInfo { name: "DAVERAGE", category: 1, description: "Average of values in a database (range with row headers) that match the criteria.", args: ARGS_DAVERAGE, examples: EXAMPLES_DAVERAGE },
    FnInfo { name: "DAY", category: 2, description: "Extracts the day of the month (1–31) from a date value. Use it to isolate the day component - for example, to check whether a transaction occurred in the first or second half of the month.", args: ARGS_DAY, examples: EXAMPLES_DAY },
    FnInfo { name: "DAYS", category: 2, description: "Returns the number of days between two dates. Use it for simple deadline calculations or duration tracking - it's just a more readable way to subtract two dates.", args: ARGS_DAYS, examples: EXAMPLES_DAYS },
    FnInfo { name: "DAYS360", category: 2, description: "Calculates the number of days between two dates using a 360-day year (twelve 30-day months). Use it for financial calculations - such as interest accrual - that follow a 30/360 day-count convention.", args: ARGS_DAYS360, examples: EXAMPLES_DAYS360 },
    FnInfo { name: "DB", category: 4, description: "Returns the depreciation of an asset for a given period using the fixed-declining-balance method. Use it when accounting rules require declining-balance depreciation - common for machinery, vehicles, and equipment.", args: ARGS_DB, examples: EXAMPLES_DB },
    FnInfo { name: "DCOUNT", category: 1, description: "Counts the cells containing numbers in a database that match the criteria.", args: ARGS_DCOUNT, examples: EXAMPLES_DCOUNT },
    FnInfo { name: "DCOUNTA", category: 1, description: "Counts all non-empty cells in a database column that match the criteria - including text entries. Use it instead of DCOUNT when the column you're counting contains text, such as names or status codes.", args: ARGS_DCOUNTA, examples: EXAMPLES_DCOUNTA },
    FnInfo { name: "DDB", category: 4, description: "Calculates depreciation using the double-declining-balance method (or any other factor you specify). Use it for assets that lose value faster in early years - it produces higher charges at the start and lower amounts later.", args: ARGS_DDB, examples: EXAMPLES_DDB },
    FnInfo { name: "DEC2BIN", category: 3, description: "Converts a decimal integer to binary. Use it to translate regular numbers into binary format for digital logic work or data encoding.", args: ARGS_DEC2BIN, examples: EXAMPLES_DEC2BIN },
    FnInfo { name: "DEC2HEX", category: 3, description: "Converts a decimal integer to hexadecimal. Use it when working with memory addresses, color codes, or any system that uses hex notation.", args: ARGS_DEC2HEX, examples: EXAMPLES_DEC2HEX },
    FnInfo { name: "DEC2OCT", category: 3, description: "Converts a decimal integer to octal (base 8). Useful in Unix/Linux contexts where file permissions and other values use octal notation.", args: ARGS_DEC2OCT, examples: EXAMPLES_DEC2OCT },
    FnInfo { name: "DECIMAL", category: 8, description: "Converts a text representation of a number in a given base into its decimal equivalent. Use it when you have numbers in binary, octal, or hexadecimal stored as text and need a decimal number to calculate with.", args: ARGS_DECIMAL, examples: EXAMPLES_DECIMAL },
    FnInfo { name: "DEGREES", category: 8, description: "Converts an angle from radians to degrees. Use it after trigonometric functions that return results in radians when you want the angle expressed in degrees for display or further calculation.", args: ARGS_DEGREES, examples: EXAMPLES_DEGREES },
    FnInfo { name: "DELTA", category: 3, description: "Tests whether two numbers are equal, returning 1 if they are and 0 otherwise - the Kronecker delta function. Use it as a compact equality check whose result can be used directly in arithmetic.", args: ARGS_DELTA, examples: EXAMPLES_DELTA },
    FnInfo { name: "DEVSQ", category: 9, description: "Returns the sum of squared deviations from the mean for a dataset: Σ(xᵢ−x̄)². Use it as an intermediate step in variance or regression calculations.", args: ARGS_DEVSQ, examples: EXAMPLES_DEVSQ },
    FnInfo { name: "DGET", category: 1, description: "Single value from a database column that matches the specified criteria, returning an error if more than one row matches.", args: ARGS_DGET, examples: EXAMPLES_DGET },
    FnInfo { name: "DISC", category: 4, description: "Returns the discount rate for a security — the annualised spread between its purchase price and redemption value.", args: ARGS_DISC, examples: EXAMPLES_DISC },
    FnInfo { name: "DMAX", category: 1, description: "Returns the largest value in a database column that meets the given criteria. Use it to find the highest figure in a filtered subset - for example, the maximum sale amount for a specific product category.", args: ARGS_DMAX, examples: EXAMPLES_DMAX },
    FnInfo { name: "DMIN", category: 1, description: "Returns the smallest value in a database column that meets the given criteria. Use it to find the lowest recorded value in a filtered set - the counterpart of DMAX.", args: ARGS_DMIN, examples: EXAMPLES_DMIN },
    FnInfo { name: "DOLLAR", category: 10, description: "Converts a number to text formatted as currency, with a specified number of decimal places and a dollar sign. Use it to embed a formatted currency value inside a text string - for example, in a generated message.", args: ARGS_DOLLAR, examples: EXAMPLES_DOLLAR },
    FnInfo { name: "DOLLARDE", category: 4, description: "Converts a price expressed in fractional dollar notation (as used in bond markets, e.g., 1.02 meaning 1 and 2/32) to a decimal price. Use it when your data comes from markets that quote in fractional form.", args: ARGS_DOLLARDE, examples: EXAMPLES_DOLLARDE },
    FnInfo { name: "DOLLARFR", category: 4, description: "Converts a decimal price back to fractional dollar notation. The reverse of DOLLARDE - use it when you need to display a price in the market's native fractional format.", args: ARGS_DOLLARFR, examples: EXAMPLES_DOLLARFR },
    FnInfo { name: "DPRODUCT", category: 1, description: "Multiplies all values in a database column that match the criteria and returns the result. Use it when you need a running product over a filtered subset of numbers - a rare but occasionally necessary calculation in scientific or financial models.", args: ARGS_DPRODUCT, examples: EXAMPLES_DPRODUCT },
    FnInfo { name: "DROP", category: 7, description: "Removes a specified number of rows or columns from the start or end of an array. Use it to skip header rows or to trim trailing rows from a returned range before using it in further calculations.", args: ARGS_DROP, examples: EXAMPLES_DROP },
    FnInfo { name: "DSTDEV", category: 1, description: "Estimates the standard deviation of values in a database column matching the criteria, treating the matching rows as a sample. Use it to measure the spread of a filtered subset of data.", args: ARGS_DSTDEV, examples: EXAMPLES_DSTDEV },
    FnInfo { name: "DSTDEVP", category: 1, description: "Like DSTDEV, but treats the filtered rows as the entire population rather than a sample. Use it when the matching records represent the complete group, not just a portion of it.", args: ARGS_DSTDEVP, examples: EXAMPLES_DSTDEVP },
    FnInfo { name: "DSUM", category: 1, description: "Adds up all values in a database column that match the specified criteria. A classic use case is totaling sales for a particular product or region within a larger table.", args: ARGS_DSUM, examples: EXAMPLES_DSUM },
    FnInfo { name: "DURATION", category: 4, description: "Returns the Macaulay duration of a bond paying periodic interest: the weighted-average time in years until its cash flows are received. Use it to compare how sensitive different bonds are to a change in interest rates.", args: ARGS_DURATION, examples: EXAMPLES_DURATION },
    FnInfo { name: "DVAR", category: 1, description: "Estimates the variance of values in a database column matching the criteria, treating the result as a sample. Variance measures how spread out values are; DVAR gives you that for a filtered subset.", args: ARGS_DVAR, examples: EXAMPLES_DVAR },
    FnInfo { name: "DVARP", category: 1, description: "Like DVAR, but assumes the matched records represent the whole population rather than a sample. Use it when your filter captures every relevant record.", args: ARGS_DVARP, examples: EXAMPLES_DVARP },
    FnInfo { name: "EDATE", category: 2, description: "Returns the date that is a specified number of months before or after a start date, landing on the same day of the month. Use it to calculate subscription renewals, installment due dates, or contract end dates.", args: ARGS_EDATE, examples: EXAMPLES_EDATE },
    FnInfo { name: "EFFECT", category: 4, description: "Returns the effective annual interest rate given a nominal rate and the number of compounding periods per year. Use it to compare loan or investment products that compound at different frequencies - daily compounding at 5% is not the same as annual 5%.", args: ARGS_EFFECT, examples: EXAMPLES_EFFECT },
    FnInfo { name: "ENCODEURL", category: 10, description: "Returns a URL-encoded string, replacing every character except letters, digits, hyphen, period, underscore and tilde with its percent-encoded UTF-8 bytes. Use it to build query strings or links from cell values that contain spaces or special characters.", args: ARGS_ENCODEURL, examples: EXAMPLES_ENCODEURL },
    FnInfo { name: "EOMONTH", category: 2, description: "Returns the last day of the month a given number of months before or after a start date. Use it to generate month-end reporting dates or to find when a monthly period closes.", args: ARGS_EOMONTH, examples: EXAMPLES_EOMONTH },
    FnInfo { name: "ERF", category: 3, description: "Returns the error function integrated between 0 and a given value, or between two limits. Used in statistics and physics for normal distribution calculations and diffusion problems.", args: ARGS_ERF, examples: EXAMPLES_ERF },
    FnInfo { name: "ERF.PRECISE", category: 3, description: "A single-argument version of ERF that always integrates from 0 to the given upper limit, with higher numerical precision. Use it when you need the standard error function with more accuracy.", args: ARGS_ERF_PRECISE, examples: EXAMPLES_ERF_PRECISE },
    FnInfo { name: "ERFC", category: 3, description: "Returns the complementary error function: 1 minus ERF. Use it when you need the probability that a value lies beyond a threshold in a normal distribution context.", args: ARGS_ERFC, examples: EXAMPLES_ERFC },
    FnInfo { name: "ERFC.PRECISE", category: 3, description: "A higher-precision version of ERFC. Use it in scientific and engineering applications where numerical accuracy is critical.", args: ARGS_ERFC_PRECISE, examples: EXAMPLES_ERFC_PRECISE },
    FnInfo { name: "ERROR.TYPE", category: 5, description: "Returns a number corresponding to the type of error in a cell (1 for #NULL!, 2 for #DIV/0!, etc.). Use it inside error-handling formulas to take different actions depending on which error occurred.", args: ARGS_ERROR_TYPE, examples: EXAMPLES_ERROR_TYPE },
    FnInfo { name: "EVEN", category: 8, description: "Rounds a number up to the nearest even integer. Use it when you need to ensure a quantity is even - for instance, packaging items that must come in pairs.", args: ARGS_EVEN, examples: EXAMPLES_EVEN },
    FnInfo { name: "EXACT", category: 10, description: "Compares two text strings and returns TRUE only if they are character-for-character identical, including case. Use it when case-sensitivity matters - \"Apple\" and \"apple\" are not equal under EXACT even though = treats them as the same.", args: ARGS_EXACT, examples: EXAMPLES_EXACT },
    FnInfo { name: "EXP", category: 8, description: "Returns e (Euler's number ≈ 2.71828) raised to the power of a given number. Use it for exponential growth and decay models, as the inverse of LN, or in any formula involving the mathematical constant e.", args: ARGS_EXP, examples: EXAMPLES_EXP },
    FnInfo { name: "EXPAND", category: 7, description: "Expands an array to a specified number of rows and columns, filling new cells with a pad value (default #N/A). Use it to ensure an array has a consistent size before combining it with other arrays of fixed dimensions.", args: ARGS_EXPAND, examples: EXAMPLES_EXPAND },
    FnInfo { name: "EXPON.DIST", category: 9, description: "Returns the exponential distribution probability - either the cumulative or probability density. Use it to model the time between events in a Poisson process, such as the probability that a customer arrives within the next minute.", args: ARGS_EXPON_DIST, examples: EXAMPLES_EXPON_DIST },
    FnInfo { name: "EXPONDIST", category: 11, description: "Compatibility name for EXPON.DIST. Prefer EXPON.DIST in new formulas.", args: ARGS_EXPONDIST, examples: EXAMPLES_EXPONDIST },
    FnInfo { name: "F.DIST", category: 9, description: "Returns the F-distribution probability (left-tailed CDF or PDF). Use it in ANOVA and regression analysis when evaluating variance ratios.", args: ARGS_F_DIST, examples: EXAMPLES_F_DIST },
    FnInfo { name: "F.DIST.RT", category: 9, description: "Returns the right-tailed F-distribution probability. Use it to find the p-value for an F-test - values near 0 indicate that the variances are significantly different.", args: ARGS_F_DIST_RT, examples: EXAMPLES_F_DIST_RT },
    FnInfo { name: "F.INV", category: 9, description: "Returns the inverse of the left-tailed F-distribution - the F-value at which the CDF equals a given probability. Use it to find critical values for F-tests or to construct F-distribution confidence intervals.", args: ARGS_F_INV, examples: EXAMPLES_F_INV },
    FnInfo { name: "F.INV.RT", category: 9, description: "Returns the inverse of the right-tailed F-distribution. Use it to find the critical F-value at a given significance level for an F-test.", args: ARGS_F_INV_RT, examples: EXAMPLES_F_INV_RT },
    FnInfo { name: "F.TEST", category: 9, description: "Returns the p-value for an F-test comparing the variances of two datasets. Use it to determine whether two groups have significantly different variability before applying certain other statistical tests.", args: ARGS_F_TEST, examples: EXAMPLES_F_TEST },
    FnInfo { name: "FACT", category: 8, description: "Returns the factorial of a non-negative integer (n! = 1 × 2 × … × n). Use it in combinatorics to count the number of ways to arrange items, or in probability formulas that require factorials.", args: ARGS_FACT, examples: EXAMPLES_FACT },
    FnInfo { name: "FACTDOUBLE", category: 8, description: "Returns the double factorial of a number (n!! = n × (n−2) × (n−4) × … down to 1 or 2). Used in combinatorics and probability, particularly with Gaussian integrals and binomial series.", args: ARGS_FACTDOUBLE, examples: EXAMPLES_FACTDOUBLE },
    FnInfo { name: "FALSE", category: 6, description: "Returns the logical value FALSE. Use it in formulas that require a literal FALSE as a function argument - for instance, as the match_type parameter in VLOOKUP to force an exact match.", args: ARGS_FALSE, examples: EXAMPLES_FALSE },
    FnInfo { name: "FDIST", category: 11, description: "Compatibility name for F.DIST.RT (right-tail F-distribution). Prefer F.DIST.RT in new formulas.", args: ARGS_FDIST, examples: EXAMPLES_FDIST },
    FnInfo { name: "FILTER", category: 7, description: "Returns only the rows (or columns) from a range that meet a specified condition. Use it instead of AutoFilter when you want filtered results to spill directly into formulas - the output updates automatically as data changes.", args: ARGS_FILTER, examples: EXAMPLES_FILTER },
    FnInfo { name: "FIND", category: 10, description: "Returns the position of one text string within another, case-sensitively. Use it to locate exactly where a substring begins - then combine with MID or LEFT to extract the relevant portion.", args: ARGS_FIND, examples: EXAMPLES_FIND },
    FnInfo { name: "FINDB", category: 10, description: "Finds the position of one text string within another, case-sensitively. Equivalent to FIND; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_FINDB, examples: EXAMPLES_FINDB },
    FnInfo { name: "FINV", category: 11, description: "Compatibility name for F.INV.RT. Prefer F.INV.RT in new formulas.", args: ARGS_FINV, examples: EXAMPLES_FINV },
    FnInfo { name: "FISHER", category: 9, description: "Returns the Fisher transformation of a correlation coefficient r, converting it to a value with approximately normal distribution. Use it to construct confidence intervals for r or to test whether two correlations are significantly different.", args: ARGS_FISHER, examples: EXAMPLES_FISHER },
    FnInfo { name: "FISHERINV", category: 9, description: "Returns the inverse of the Fisher transformation - converts a Fisher z-value back to a correlation coefficient. Use it after computing confidence intervals in z-space to report results as r-values.", args: ARGS_FISHERINV, examples: EXAMPLES_FISHERINV },
    FnInfo { name: "FIXED", category: 10, description: "Rounds a number to a specified number of decimal places and returns it as formatted text, optionally with thousands separators. Use it to embed a formatted number inside a text formula without changing the cell's number format.", args: ARGS_FIXED, examples: EXAMPLES_FIXED },
    FnInfo { name: "FLOOR", category: 8, description: "Rounds a number down to the nearest multiple of a significance value. Use it when you always want to round down to a specific increment - for example, discarding partial hours when computing billable time.", args: ARGS_FLOOR, examples: EXAMPLES_FLOOR },
    FnInfo { name: "FLOOR.MATH", category: 8, description: "Rounds a number down to the nearest multiple of significance, with a mode argument controlling behavior for negative numbers. More flexible than FLOOR when you need consistent rounding across positive and negative values.", args: ARGS_FLOOR_MATH, examples: EXAMPLES_FLOOR_MATH },
    FnInfo { name: "FLOOR.PRECISE", category: 8, description: "Rounds a number down toward negative infinity to the nearest multiple of significance, regardless of sign. Use it for consistent rounding direction across both positive and negative numbers.", args: ARGS_FLOOR_PRECISE, examples: EXAMPLES_FLOOR_PRECISE },
    FnInfo { name: "FORECAST", category: 9, description: "Predicts a future value along a linear trend fitted to existing data. Equivalent to FORECAST.LINEAR.", args: ARGS_FORECAST, examples: EXAMPLES_FORECAST },
    FnInfo { name: "FORECAST.LINEAR", category: 9, description: "Predicts a future value by fitting a straight line through existing x/y pairs using least squares regression.", args: ARGS_FORECAST_LINEAR, examples: EXAMPLES_FORECAST_LINEAR },
    FnInfo { name: "FORMULATEXT", category: 7, description: "Returns the formula in a referenced cell as a text string. Use it to display or audit formulas - for example, to show the formula alongside its result in a report.", args: ARGS_FORMULATEXT, examples: EXAMPLES_FORMULATEXT },
    FnInfo { name: "FREQUENCY", category: 9, description: "Returns a vertical array of counts showing how many values fall into each of the specified bins. Returns one more element than bins_array to catch values above the highest bin.", args: ARGS_FREQUENCY, examples: EXAMPLES_FREQUENCY },
    FnInfo { name: "FTEST", category: 11, description: "Compatibility name for F.TEST. Prefer F.TEST in new formulas.", args: ARGS_FTEST, examples: EXAMPLES_FTEST },
    FnInfo { name: "FV", category: 4, description: "Calculates the future value of an investment based on regular payments and a constant interest rate. Use it to project how much money you'll have after making regular contributions - like a retirement savings plan.", args: ARGS_FV, examples: EXAMPLES_FV },
    FnInfo { name: "FVSCHEDULE", category: 4, description: "Returns the future value of an initial principal after applying a schedule of variable interest rates — useful for modelling adjustable-rate loans or investments.", args: ARGS_FVSCHEDULE, examples: EXAMPLES_FVSCHEDULE },
    FnInfo { name: "GAMMA", category: 9, description: "Returns the value of the gamma function Γ(x), which extends the factorial to non-integer values (Γ(n) = (n-1)! for positive integers). Use it in advanced probability and statistics.", args: ARGS_GAMMA, examples: EXAMPLES_GAMMA },
    FnInfo { name: "GAMMA.DIST", category: 9, description: "Returns the gamma distribution probability (CDF or PDF). Use it to model waiting times and other positive-valued data.", args: ARGS_GAMMA_DIST, examples: EXAMPLES_GAMMA_DIST },
    FnInfo { name: "GAMMA.INV", category: 9, description: "Returns the inverse of the gamma cumulative distribution - the value at which the CDF equals a given probability. Use it for quantile calculations with gamma-distributed data.", args: ARGS_GAMMA_INV, examples: EXAMPLES_GAMMA_INV },
    FnInfo { name: "GAMMADIST", category: 11, description: "Returns the gamma distribution probability - an older function name for what is now GAMMA.DIST. Use it to model waiting times or other positive-valued data following a gamma distribution.", args: ARGS_GAMMADIST, examples: EXAMPLES_GAMMADIST },
    FnInfo { name: "GAMMAINV", category: 11, description: "Compatibility name for GAMMA.INV. Prefer GAMMA.INV in new formulas.", args: ARGS_GAMMAINV, examples: EXAMPLES_GAMMAINV },
    FnInfo { name: "GAMMALN", category: 9, description: "Returns the natural logarithm of the gamma function. Use it to avoid numeric overflow when computing large factorials or gamma values - working in log-space keeps numbers manageable.", args: ARGS_GAMMALN, examples: EXAMPLES_GAMMALN },
    FnInfo { name: "GAMMALN.PRECISE", category: 9, description: "A higher-precision version of GAMMALN, using a more accurate algorithm. Use it when numerical precision matters in scientific or statistical computations.", args: ARGS_GAMMALN_PRECISE, examples: EXAMPLES_GAMMALN_PRECISE },
    FnInfo { name: "GAUSS", category: 9, description: "Returns the probability that a standard normal variable falls between 0 and z - equal to Φ(z) − 0.5. Use it when you need the one-sided probability from the mean to a specific z-score.", args: ARGS_GAUSS, examples: EXAMPLES_GAUSS },
    FnInfo { name: "GCD", category: 8, description: "Returns the greatest common divisor of two or more integers - the largest number that divides all of them evenly. Use it to simplify fractions or to find the largest common factor shared between quantities.", args: ARGS_GCD, examples: EXAMPLES_GCD },
    FnInfo { name: "GEOMEAN", category: 9, description: "Returns the geometric mean of a set of positive numbers. Use it to average rates of change or growth rates - for instance, the average annual return of an investment, where the geometric mean correctly accounts for compounding.", args: ARGS_GEOMEAN, examples: EXAMPLES_GEOMEAN },
    FnInfo { name: "GESTEP", category: 3, description: "Returns 1 if a number is greater than or equal to a step value, and 0 otherwise. Use it to implement threshold comparisons in engineering models without writing an IF formula.", args: ARGS_GESTEP, examples: EXAMPLES_GESTEP },
    FnInfo { name: "GROWTH", category: 9, description: "Returns predicted y-values along an exponential trend curve fitted to known data. The exponential counterpart to TREND.", args: ARGS_GROWTH, examples: EXAMPLES_GROWTH },
    FnInfo { name: "HARMEAN", category: 9, description: "Returns the harmonic mean of a set of numbers. Use it to average rates - speeds, prices per unit, or yields - where the reciprocal relationship matters more than simple averaging.", args: ARGS_HARMEAN, examples: EXAMPLES_HARMEAN },
    FnInfo { name: "HEX2BIN", category: 3, description: "Converts a hexadecimal number to binary. Use it to inspect the individual bits of a hex value - common in network protocols and hardware analysis.", args: ARGS_HEX2BIN, examples: EXAMPLES_HEX2BIN },
    FnInfo { name: "HEX2DEC", category: 3, description: "Converts a hexadecimal number to decimal. Use it to translate memory addresses, web color codes, or protocol fields into regular numbers.", args: ARGS_HEX2DEC, examples: EXAMPLES_HEX2DEC },
    FnInfo { name: "HEX2OCT", category: 3, description: "Converts a hexadecimal number to octal. A utility for moving between hex and octal representations when both notations appear in the same system.", args: ARGS_HEX2OCT, examples: EXAMPLES_HEX2OCT },
    FnInfo { name: "HLOOKUP", category: 7, description: "Looks up a value in the first row of a table and returns a value from the same column a specified number of rows down. Use it for horizontal lookup tables where categories are in the first row and data sits below them.", args: ARGS_HLOOKUP, examples: EXAMPLES_HLOOKUP },
    FnInfo { name: "HOUR", category: 2, description: "Extracts the hour component (0–23) from a time value. Use it to group transactions by time of day or to filter records to a specific hour.", args: ARGS_HOUR, examples: EXAMPLES_HOUR },
    FnInfo { name: "HSTACK", category: 7, description: "Combines multiple arrays or ranges side by side (horizontally) into a single array. Use it to merge separate datasets that have the same number of rows into one wider table.", args: ARGS_HSTACK, examples: EXAMPLES_HSTACK },
    FnInfo { name: "HYPERLINK", category: 7, description: "Creates a clickable link in the cell and returns the text to display. The target can be a web page, an email address or, prefixed with \"#\", a cell in this workbook. The link lives as long as the formula produces it and cannot be edited from the cell.", args: ARGS_HYPERLINK, examples: EXAMPLES_HYPERLINK },
    FnInfo { name: "HYPGEOM.DIST", category: 9, description: "Returns the hypergeometric distribution probability - the probability of exactly k successes when drawing n items without replacement from a population of N containing K successes. Use it for quality sampling when items are not returned after each draw.", args: ARGS_HYPGEOM_DIST, examples: EXAMPLES_HYPGEOM_DIST },
    FnInfo { name: "HYPGEOMDIST", category: 11, description: "Compatibility name for HYPGEOM.DIST (non-cumulative form). Prefer HYPGEOM.DIST in new formulas.", args: ARGS_HYPGEOMDIST, examples: EXAMPLES_HYPGEOMDIST },
    FnInfo { name: "IF", category: 6, description: "Returns one value when a condition is TRUE and a different value when it is FALSE. The most fundamental branching function in Excel - use it whenever your output depends on whether a condition is met.", args: ARGS_IF, examples: EXAMPLES_IF },
    FnInfo { name: "IFERROR", category: 6, description: "Returns a value you specify if a formula produces any error; otherwise returns the formula's normal result. Use it to replace error codes with a blank, zero, or friendly message - most often around VLOOKUP or division formulas.", args: ARGS_IFERROR, examples: EXAMPLES_IFERROR },
    FnInfo { name: "IFNA", category: 6, description: "Returns the value you specify only if the formula produces #N/A; all other errors pass through unchanged. Use it when you specifically want to catch \"not found\" from lookups without suppressing other error types.", args: ARGS_IFNA, examples: EXAMPLES_IFNA },
    FnInfo { name: "IFS", category: 6, description: "Tests multiple conditions in order and returns the value associated with the first TRUE one. Use it as a cleaner replacement for nested IF formulas when you have three or more distinct branches.", args: ARGS_IFS, examples: EXAMPLES_IFS },
    FnInfo { name: "IMABS", category: 3, description: "Returns the modulus (absolute value) of a complex number - its distance from the origin in the complex plane. Use it to find the magnitude of a complex quantity such as an impedance or a phasor.", args: ARGS_IMABS, examples: EXAMPLES_IMABS },
    FnInfo { name: "IMAGINARY", category: 3, description: "Extracts the imaginary part from a complex number string. Use it when you need just the \"b\" coefficient from \"a+bi\" for further calculations.", args: ARGS_IMAGINARY, examples: EXAMPLES_IMAGINARY },
    FnInfo { name: "IMARGUMENT", category: 3, description: "Returns the angle (argument) of a complex number in radians - the angle it makes with the positive real axis. Use it in signal processing to find the phase of a complex quantity.", args: ARGS_IMARGUMENT, examples: EXAMPLES_IMARGUMENT },
    FnInfo { name: "IMCONJUGATE", category: 3, description: "Returns the complex conjugate of a complex number - same real part, negated imaginary part. Use it in complex division or AC circuit analysis to simplify expressions.", args: ARGS_IMCONJUGATE, examples: EXAMPLES_IMCONJUGATE },
    FnInfo { name: "IMCOS", category: 3, description: "Returns the cosine of a complex number. Used in advanced mathematical and engineering analysis where trigonometric functions take complex arguments.", args: ARGS_IMCOS, examples: EXAMPLES_IMCOS },
    FnInfo { name: "IMCOSH", category: 3, description: "Returns the hyperbolic cosine of a complex number. Appears in advanced mathematics and physics involving complex arguments to hyperbolic functions.", args: ARGS_IMCOSH, examples: EXAMPLES_IMCOSH },
    FnInfo { name: "IMCOT", category: 3, description: "Returns the cotangent of a complex number. A specialized function for advanced mathematical derivations.", args: ARGS_IMCOT, examples: EXAMPLES_IMCOT },
    FnInfo { name: "IMCSC", category: 3, description: "Returns the cosecant (1/sin) of a complex number. Used in specialized mathematical computations.", args: ARGS_IMCSC, examples: EXAMPLES_IMCSC },
    FnInfo { name: "IMCSCH", category: 3, description: "Returns the hyperbolic cosecant of a complex number. Appears in advanced physics and mathematics.", args: ARGS_IMCSCH, examples: EXAMPLES_IMCSCH },
    FnInfo { name: "IMDIV", category: 3, description: "Divides one complex number by another and returns the result as a complex number. Use it for complex arithmetic in circuit analysis or signal processing.", args: ARGS_IMDIV, examples: EXAMPLES_IMDIV },
    FnInfo { name: "IMEXP", category: 3, description: "Returns e raised to the power of a complex number. Essential in signal analysis and Fourier-related calculations where complex exponentials appear.", args: ARGS_IMEXP, examples: EXAMPLES_IMEXP },
    FnInfo { name: "IMLN", category: 3, description: "Returns the natural logarithm of a complex number. Use it in engineering and physics where the log of a complex quantity is needed.", args: ARGS_IMLN, examples: EXAMPLES_IMLN },
    FnInfo { name: "IMLOG10", category: 3, description: "Returns the base-10 logarithm of a complex number. Use it in decibel calculations or other logarithmic engineering measures with complex inputs.", args: ARGS_IMLOG10, examples: EXAMPLES_IMLOG10 },
    FnInfo { name: "IMLOG2", category: 3, description: "Returns the base-2 logarithm of a complex number. Useful in information theory and digital signal processing with complex inputs.", args: ARGS_IMLOG2, examples: EXAMPLES_IMLOG2 },
    FnInfo { name: "IMPOWER", category: 3, description: "Raises a complex number to a given power and returns the result as a complex number. Use it in physics, control theory, or mathematical analysis.", args: ARGS_IMPOWER, examples: EXAMPLES_IMPOWER },
    FnInfo { name: "IMPRODUCT", category: 3, description: "Multiplies two or more complex numbers together. Use it to chain complex multiplications in AC circuit or signal-processing calculations.", args: ARGS_IMPRODUCT, examples: EXAMPLES_IMPRODUCT },
    FnInfo { name: "IMREAL", category: 3, description: "Extracts the real part from a complex number string. Use it when you need just the \"a\" coefficient from \"a+bi\" for further arithmetic.", args: ARGS_IMREAL, examples: EXAMPLES_IMREAL },
    FnInfo { name: "IMSEC", category: 3, description: "Returns the secant (1/cos) of a complex number. A specialized function for advanced mathematical use cases.", args: ARGS_IMSEC, examples: EXAMPLES_IMSEC },
    FnInfo { name: "IMSECH", category: 3, description: "Returns the hyperbolic secant of a complex number. Appears in advanced mathematical and physical derivations.", args: ARGS_IMSECH, examples: EXAMPLES_IMSECH },
    FnInfo { name: "IMSIN", category: 3, description: "Returns the sine of a complex number. Used in Fourier analysis, quantum mechanics, and other fields involving complex arguments to sine.", args: ARGS_IMSIN, examples: EXAMPLES_IMSIN },
    FnInfo { name: "IMSINH", category: 3, description: "Returns the hyperbolic sine of a complex number. Used in advanced physics and mathematics involving hyperbolic functions of complex arguments.", args: ARGS_IMSINH, examples: EXAMPLES_IMSINH },
    FnInfo { name: "IMSQRT", category: 3, description: "Returns the principal square root of a complex number. Use it to take the square root of a negative or complex quantity without getting an error.", args: ARGS_IMSQRT, examples: EXAMPLES_IMSQRT },
    FnInfo { name: "IMSUB", category: 3, description: "Subtracts one complex number from another and returns the result as a complex number. Use it for complex arithmetic - for instance, finding the difference between two phasors.", args: ARGS_IMSUB, examples: EXAMPLES_IMSUB },
    FnInfo { name: "IMSUM", category: 3, description: "Adds two or more complex numbers together. Use it to sum phasors or complex vectors in electrical or mechanical engineering analysis.", args: ARGS_IMSUM, examples: EXAMPLES_IMSUM },
    FnInfo { name: "IMTAN", category: 3, description: "Returns the tangent of a complex number. A specialized function for advanced mathematical computations.", args: ARGS_IMTAN, examples: EXAMPLES_IMTAN },
    FnInfo { name: "INDEX", category: 7, description: "Returns the value at a specified row and column within a range. Most often combined with MATCH to create a flexible two-way lookup that works from left to right - unlike VLOOKUP.", args: ARGS_INDEX, examples: EXAMPLES_INDEX },
    FnInfo { name: "INDIRECT", category: 7, description: "Returns a cell or range reference built from a text string, evaluated at runtime. Use it to create dynamic references - for instance, referencing a sheet name stored in a cell, or building a range address from row and column variables.", args: ARGS_INDIRECT, examples: EXAMPLES_INDIRECT },
    FnInfo { name: "INFO", category: 5, description: "Returns information about the current operating environment - such as the Excel version, operating system, or number of sheets. Use it for diagnostics or to make formulas behave differently across environments.", args: ARGS_INFO, examples: EXAMPLES_INFO },
    FnInfo { name: "INT", category: 8, description: "Rounds a number down to the nearest integer, toward negative infinity. Use it to truncate a decimal to a whole number - but note that for negative numbers, =INT(-4.2) returns -5, not -4; use TRUNC if you always want rounding toward zero.", args: ARGS_INT, examples: EXAMPLES_INT },
    FnInfo { name: "INTERCEPT", category: 9, description: "Returns the y-intercept of the linear regression line through a set of data points. Use it with SLOPE to build a simple linear model: predicted_y = SLOPE × x + INTERCEPT.", args: ARGS_INTERCEPT, examples: EXAMPLES_INTERCEPT },
    FnInfo { name: "INTRATE", category: 4, description: "Returns the effective annual interest rate for a fully invested security — one that pays no periodic coupons but instead returns a lump sum at maturity.", args: ARGS_INTRATE, examples: EXAMPLES_INTRATE },
    FnInfo { name: "IPMT", category: 4, description: "Returns the interest portion of a specific loan payment. Use it to see exactly how much of a given month's payment goes toward interest versus principal.", args: ARGS_IPMT, examples: EXAMPLES_IPMT },
    FnInfo { name: "IRR", category: 4, description: "Calculates the Internal Rate of Return for a series of cash flows. Use it to evaluate whether an investment project is worthwhile - the IRR is the discount rate that makes the NPV equal to zero, and you compare it against your required return.", args: ARGS_IRR, examples: EXAMPLES_IRR },
    FnInfo { name: "ISBLANK", category: 5, description: "Returns TRUE if a cell is completely empty, FALSE otherwise. Use it to check for missing data before performing calculations, or to drive conditional formatting on empty cells.", args: ARGS_ISBLANK, examples: EXAMPLES_ISBLANK },
    FnInfo { name: "ISERR", category: 5, description: "Returns TRUE if a cell contains any error except #N/A. Use it when you want to catch all errors except #N/A separately - distinguishing \"not found\" from other problems.", args: ARGS_ISERR, examples: EXAMPLES_ISERR },
    FnInfo { name: "ISERROR", category: 5, description: "Returns TRUE if a cell contains any error value, including #N/A. Use it as a general error trap to display a friendly message instead of an error code.", args: ARGS_ISERROR, examples: EXAMPLES_ISERROR },
    FnInfo { name: "ISEVEN", category: 5, description: "Returns TRUE if a number is even, FALSE if odd. Use it to alternate row styles in a table (combined with ROW()), to flag even quantities, or as a simple parity check.", args: ARGS_ISEVEN, examples: EXAMPLES_ISEVEN },
    FnInfo { name: "ISFORMULA", category: 5, description: "Returns TRUE if a cell contains a formula, FALSE if it contains a plain value. Use it to audit spreadsheets and identify which cells are computed versus hard-coded.", args: ARGS_ISFORMULA, examples: EXAMPLES_ISFORMULA },
    FnInfo { name: "ISLOGICAL", category: 5, description: "Returns TRUE if a cell contains a logical value (TRUE or FALSE). Use it to validate inputs or to distinguish logical values from numbers and text in mixed-type data.", args: ARGS_ISLOGICAL, examples: EXAMPLES_ISLOGICAL },
    FnInfo { name: "ISNA", category: 5, description: "Returns TRUE if a cell contains the #N/A error. Use it specifically to detect \"not found\" results from lookup functions without trapping other error types.", args: ARGS_ISNA, examples: EXAMPLES_ISNA },
    FnInfo { name: "ISNONTEXT", category: 5, description: "Returns TRUE if a cell does not contain text - including numbers, logical values, dates, errors, and blanks. Use it to validate that a field contains a non-text value.", args: ARGS_ISNONTEXT, examples: EXAMPLES_ISNONTEXT },
    FnInfo { name: "ISNUMBER", category: 5, description: "Returns TRUE if a cell contains a number. Use it to validate numeric inputs or to filter mixed-type arrays where only numbers should be processed.", args: ARGS_ISNUMBER, examples: EXAMPLES_ISNUMBER },
    FnInfo { name: "ISO.CEILING", category: 8, description: "Rounds a number up toward positive infinity to the nearest multiple of significance. Equivalent to CEILING.PRECISE - provided for ISO standard compatibility.", args: ARGS_ISO_CEILING, examples: EXAMPLES_ISO_CEILING },
    FnInfo { name: "ISODD", category: 5, description: "Returns TRUE if a number is odd, FALSE if even. Use it alongside ISEVEN for alternating logic - for instance, treating odd-numbered periods differently from even ones.", args: ARGS_ISODD, examples: EXAMPLES_ISODD },
    FnInfo { name: "ISOMITTED", category: 5, description: "Returns TRUE if an argument passed to a LAMBDA is missing (omitted by the caller). Use it inside LAMBDA definitions to detect optional arguments and supply default values.", args: ARGS_ISOMITTED, examples: EXAMPLES_ISOMITTED },
    FnInfo { name: "ISOWEEKNUM", category: 2, description: "Returns the ISO week number (1–53) of a given date, following the international standard where weeks start on Monday and week 1 contains the year's first Thursday. Use it for scheduling in industries that track work by ISO week numbers.", args: ARGS_ISOWEEKNUM, examples: EXAMPLES_ISOWEEKNUM },
    FnInfo { name: "ISPMT", category: 4, description: "Returns the interest paid during a specific period of a loan assuming simple interest (equal principal payments each period). It differs from IPMT in its loan structure assumption. Use it for loans structured on a simple-interest basis.", args: ARGS_ISPMT, examples: EXAMPLES_ISPMT },
    FnInfo { name: "ISREF", category: 5, description: "Returns TRUE if a value is a valid cell reference. Use it to check whether an INDIRECT formula produced a valid reference before using it.", args: ARGS_ISREF, examples: EXAMPLES_ISREF },
    FnInfo { name: "ISTEXT", category: 5, description: "Returns TRUE if a cell contains text. Use it to validate text inputs, filter text values in arrays, or guard against text accidentally entering a numeric calculation.", args: ARGS_ISTEXT, examples: EXAMPLES_ISTEXT },
    FnInfo { name: "KURT", category: 9, description: "Returns the kurtosis of a dataset - a measure of how heavy the tails are compared to a normal distribution. Positive kurtosis means more extreme outliers than normal; negative means fewer. Use it to understand whether your data has unusual outlier behavior.", args: ARGS_KURT, examples: EXAMPLES_KURT },
    FnInfo { name: "LAMBDA", category: 6, description: "Defines a custom, reusable function with named parameters that you can store in the Name Manager and call like any built-in function. Use it to package a complex formula you repeat often into a named function, making your workbook easier to maintain and understand.", args: ARGS_LAMBDA, examples: EXAMPLES_LAMBDA },
    FnInfo { name: "LARGE", category: 9, description: "Returns the k-th largest value in a dataset. Use it to find top-N values - the second-highest score, third-largest sale - without sorting the data.", args: ARGS_LARGE, examples: EXAMPLES_LARGE },
    FnInfo { name: "LCM", category: 8, description: "Returns the least common multiple of two or more integers - the smallest number that is a multiple of all the supplied values. Use it to synchronize repeating events or to find a common denominator.", args: ARGS_LCM, examples: EXAMPLES_LCM },
    FnInfo { name: "LEFT", category: 10, description: "Returns the specified number of characters from the start of a text string. Use it to extract a prefix - for instance, the first three characters of a product code.", args: ARGS_LEFT, examples: EXAMPLES_LEFT },
    FnInfo { name: "LEFTB", category: 10, description: "Returns the first characters of a text string. Equivalent to LEFT; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_LEFTB, examples: EXAMPLES_LEFTB },
    FnInfo { name: "LEN", category: 10, description: "Returns the number of characters in a text string. Use it to check entry lengths - validating that a field isn't too long, detecting trailing spaces, or building dynamic formulas that depend on string length.", args: ARGS_LEN, examples: EXAMPLES_LEN },
    FnInfo { name: "LENB", category: 10, description: "Returns the number of characters in a text string. Equivalent to LEN; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_LENB, examples: EXAMPLES_LENB },
    FnInfo { name: "LET", category: 6, description: "Assigns names to intermediate calculation results within a formula, letting you reuse them without repeating the expression. Use it to make complex formulas more readable and to avoid calculating the same subexpression multiple times.", args: ARGS_LET, examples: EXAMPLES_LET },
    FnInfo { name: "LINEST", category: 9, description: "Returns the parameters of a linear regression as an array. Enter as an array formula. When stats is TRUE, five rows of statistics including R² and standard errors are returned.", args: ARGS_LINEST, examples: EXAMPLES_LINEST },
    FnInfo { name: "LN", category: 8, description: "Returns the natural logarithm of a number (logarithm base e). Use it for exponential growth/decay analysis, probability distributions, and any formula where the natural log is required.", args: ARGS_LN, examples: EXAMPLES_LN },
    FnInfo { name: "LOG", category: 8, description: "Returns the logarithm of a number to a specified base (default is 10). Use it when working in a particular base - base-2 for information theory, base-10 for decibels, or a custom base for specialized formulas.", args: ARGS_LOG, examples: EXAMPLES_LOG },
    FnInfo { name: "LOG10", category: 8, description: "Returns the base-10 logarithm of a number. Use it for decibel calculations, pH calculations, and any formula where common (base-10) logarithms are the standard.", args: ARGS_LOG10, examples: EXAMPLES_LOG10 },
    FnInfo { name: "LOGEST", category: 9, description: "Fits an exponential curve to data and returns the parameters as an array. The exponential equivalent of LINEST.", args: ARGS_LOGEST, examples: EXAMPLES_LOGEST },
    FnInfo { name: "LOGINV", category: 11, description: "Compatibility name for LOGNORM.INV. Prefer LOGNORM.INV in new formulas.", args: ARGS_LOGINV, examples: EXAMPLES_LOGINV },
    FnInfo { name: "LOGNORM.DIST", category: 9, description: "Returns the log-normal distribution probability (CDF or PDF). Use it to model data that is the product of many positive factors - stock prices, income distributions, particle sizes.", args: ARGS_LOGNORM_DIST, examples: EXAMPLES_LOGNORM_DIST },
    FnInfo { name: "LOGNORM.INV", category: 9, description: "Returns the inverse of the log-normal cumulative distribution - the value at a given percentile. Use it to find percentile values for a log-normally distributed variable.", args: ARGS_LOGNORM_INV, examples: EXAMPLES_LOGNORM_INV },
    FnInfo { name: "LOGNORMDIST", category: 11, description: "Compatibility name for LOGNORM.DIST (cumulative form). Prefer LOGNORM.DIST in new formulas.", args: ARGS_LOGNORMDIST, examples: EXAMPLES_LOGNORMDIST },
    FnInfo { name: "LOOKUP", category: 7, description: "Searches a one-row or one-column range for a value and returns a corresponding value from another range. An older function largely superseded by VLOOKUP and XLOOKUP, but still useful for approximate-match lookups in sorted data.", args: ARGS_LOOKUP, examples: EXAMPLES_LOOKUP },
    FnInfo { name: "LOWER", category: 10, description: "Converts all letters in a text string to lowercase. Use it to normalize text before comparing or storing it - for instance, ensuring all email addresses are consistently lowercase.", args: ARGS_LOWER, examples: EXAMPLES_LOWER },
    FnInfo { name: "MAKEARRAY", category: 6, description: "Creates an array of a specified size by calling a LAMBDA with the 1-based row and column index for each cell.", args: ARGS_MAKEARRAY, examples: EXAMPLES_MAKEARRAY },
    FnInfo { name: "MAP", category: 6, description: "Applies a LAMBDA function to each element of one or more arrays and returns an array of results. Use it to transform every value in a list with a custom calculation - a type-safe alternative to array formulas.", args: ARGS_MAP, examples: EXAMPLES_MAP },
    FnInfo { name: "MATCH", category: 7, description: "Searches for a value in a range and returns its relative position. Most often paired with INDEX for flexible lookups; also useful on its own to find where an item sits in a list.", args: ARGS_MATCH, examples: EXAMPLES_MATCH },
    FnInfo { name: "MAX", category: 9, description: "Returns the largest value in a set of numbers. Use it to find the peak figure in a list - highest sales amount, latest date, or fastest time.", args: ARGS_MAX, examples: EXAMPLES_MAX },
    FnInfo { name: "MAXA", category: 9, description: "Returns the largest value in a range, treating text as 0 and TRUE as 1. Use it when you want the maximum across a mixed-type range and need non-numeric values to be counted rather than skipped.", args: ARGS_MAXA, examples: EXAMPLES_MAXA },
    FnInfo { name: "MAXIFS", category: 9, description: "Returns the maximum value among cells that meet one or more conditions. Use it to find the highest value within a filtered group - for instance, the largest sale in the West region.", args: ARGS_MAXIFS, examples: EXAMPLES_MAXIFS },
    FnInfo { name: "MDETERM", category: 8, description: "Returns the determinant of a square matrix. Use it in linear algebra - for instance, to check whether a system of equations has a unique solution (a non-zero determinant) or to apply Cramer's rule.", args: ARGS_MDETERM, examples: EXAMPLES_MDETERM },
    FnInfo { name: "MDURATION", category: 4, description: "Returns the modified Macaulay duration of a bond with an assumed par value of $100. It rescales DURATION by the yield per period, giving the approximate percentage change in price for a one-point change in yield.", args: ARGS_MDURATION, examples: EXAMPLES_MDURATION },
    FnInfo { name: "MEDIAN", category: 9, description: "Returns the middle value of a sorted dataset - half the values are above it and half below. Use it as a more outlier-resistant measure of center than the average.", args: ARGS_MEDIAN, examples: EXAMPLES_MEDIAN },
    FnInfo { name: "MID", category: 10, description: "Returns a specified number of characters from a text string, starting at a given position. Use it to extract a substring from the middle of text - pulling the area code from a phone number or a segment from a fixed-format code.", args: ARGS_MID, examples: EXAMPLES_MID },
    FnInfo { name: "MIDB", category: 10, description: "Returns a run of characters from the middle of a text string. Equivalent to MID; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_MIDB, examples: EXAMPLES_MIDB },
    FnInfo { name: "MIN", category: 9, description: "Returns the smallest value in a set of numbers. Use it to find the minimum - lowest score, earliest date, smallest quantity - in a list or range.", args: ARGS_MIN, examples: EXAMPLES_MIN },
    FnInfo { name: "MINA", category: 9, description: "Returns the smallest value in a range, treating text as 0 and FALSE as 0. The counterpart of MAXA - use it when non-numeric entries should be considered in the minimum calculation.", args: ARGS_MINA, examples: EXAMPLES_MINA },
    FnInfo { name: "MINIFS", category: 9, description: "Returns the minimum value among cells that meet one or more conditions. Use it to find the lowest value within a filtered subset - the smallest order, earliest date within a category.", args: ARGS_MINIFS, examples: EXAMPLES_MINIFS },
    FnInfo { name: "MINUTE", category: 2, description: "Extracts the minute component (0–59) from a time value. Use it whenever you need the minute portion of a timestamp - for instance, to check whether a meeting started on time.", args: ARGS_MINUTE, examples: EXAMPLES_MINUTE },
    FnInfo { name: "MINVERSE", category: 8, description: "Returns the inverse of a square matrix. Use it in linear algebra to solve systems of equations, since multiplying a matrix by its inverse yields the identity matrix. Enter as an array formula over a range the same size as the input.", args: ARGS_MINVERSE, examples: EXAMPLES_MINVERSE },
    FnInfo { name: "MIRR", category: 4, description: "Returns the Modified Internal Rate of Return, which accounts for different financing and reinvestment rates. Use it when the standard IRR assumption - that cash flows are reinvested at the IRR - is unrealistic.", args: ARGS_MIRR, examples: EXAMPLES_MIRR },
    FnInfo { name: "MMULT", category: 8, description: "Multiplies two matrices and returns the result matrix. Use it for matrix arithmetic in linear algebra, portfolio analysis, or any application requiring matrix multiplication. Enter as an array formula over a range sized rows(array1) × cols(array2).", args: ARGS_MMULT, examples: EXAMPLES_MMULT },
    FnInfo { name: "MOD", category: 8, description: "Returns the remainder after dividing one number by another. Use it to detect multiples (MOD(n, 3)=0 means n is divisible by 3), alternate row patterns (odd/even), or wrap a numeric sequence.", args: ARGS_MOD, examples: EXAMPLES_MOD },
    FnInfo { name: "MODE", category: 11, description: "Compatibility name for MODE.SNGL. Prefer MODE.SNGL in new formulas.", args: ARGS_MODE, examples: EXAMPLES_MODE },
    FnInfo { name: "MODE.MULT", category: 9, description: "Returns all values that appear most frequently in a dataset as a vertical array. Use instead of MODE.SNGL when there may be multiple modes.", args: ARGS_MODE_MULT, examples: EXAMPLES_MODE_MULT },
    FnInfo { name: "MODE.SNGL", category: 9, description: "Returns the single most frequently occurring value in a dataset. If there are multiple modes, returns the smallest.", args: ARGS_MODE_SNGL, examples: EXAMPLES_MODE_SNGL },
    FnInfo { name: "MONTH", category: 2, description: "Extracts the month number (1–12) from a date. Use it to group data by month, build pivot helper columns, or test whether a date falls in a particular month.", args: ARGS_MONTH, examples: EXAMPLES_MONTH },
    FnInfo { name: "MROUND", category: 8, description: "Rounds a number to the nearest multiple of a specified value. Use it to round prices to the nearest nickel, booking times to the nearest 15 minutes, or quantities to the nearest dozen.", args: ARGS_MROUND, examples: EXAMPLES_MROUND },
    FnInfo { name: "MULTINOMIAL", category: 8, description: "Returns the multinomial coefficient - the number of ways to partition a set into ordered groups of given sizes. Used in combinatorics and probability theory for counting problems with multiple groups.", args: ARGS_MULTINOMIAL, examples: EXAMPLES_MULTINOMIAL },
    FnInfo { name: "MUNIT", category: 8, description: "Returns the unit (identity) matrix of a given dimension - a square matrix with 1s on the diagonal and 0s elsewhere. Use it as a starting point for matrix operations or to build identity-based transformations.", args: ARGS_MUNIT, examples: EXAMPLES_MUNIT },
    FnInfo { name: "N", category: 5, description: "Converts a value to a number: TRUE becomes 1, FALSE becomes 0, text becomes 0, and a number is unchanged. Use it to coerce logical or text values into numbers when a formula requires numeric input.", args: ARGS_N, examples: EXAMPLES_N },
    FnInfo { name: "NA", category: 5, description: "Returns the #N/A error value deliberately. Use it to mark missing or unavailable data in a range so that charts skip the gap and lookups handle it explicitly rather than treating it as zero.", args: ARGS_NA, examples: EXAMPLES_NA },
    FnInfo { name: "NEGBINOM.DIST", category: 9, description: "Returns the negative binomial distribution probability - the probability of exactly k failures before achieving the r-th success. Use it in reliability testing and sequential sampling scenarios.", args: ARGS_NEGBINOM_DIST, examples: EXAMPLES_NEGBINOM_DIST },
    FnInfo { name: "NEGBINOMDIST", category: 11, description: "Compatibility name for NEGBINOM.DIST (non-cumulative form). Prefer NEGBINOM.DIST in new formulas.", args: ARGS_NEGBINOMDIST, examples: EXAMPLES_NEGBINOMDIST },
    FnInfo { name: "NETWORKDAYS", category: 2, description: "Counts the number of working days (Monday–Friday) between two dates, optionally excluding a list of holidays. Use it to calculate how many business days remain until a deadline or between two events.", args: ARGS_NETWORKDAYS, examples: EXAMPLES_NETWORKDAYS },
    FnInfo { name: "NETWORKDAYS.INTL", category: 2, description: "Like NETWORKDAYS, but lets you define which days of the week are the weekend using a mask or preset code. Use it for international teams where the weekend might be Friday–Saturday or another combination.", args: ARGS_NETWORKDAYS_INTL, examples: EXAMPLES_NETWORKDAYS_INTL },
    FnInfo { name: "NOMINAL", category: 4, description: "Returns the nominal annual interest rate given an effective rate and the number of compounding periods per year. The reverse of EFFECT - use it to back-calculate the stated rate from an observed effective rate.", args: ARGS_NOMINAL, examples: EXAMPLES_NOMINAL },
    FnInfo { name: "NORM.DIST", category: 9, description: "Returns the normal distribution probability (CDF or PDF) for a given mean and standard deviation. Use it to find how likely a value is under a normal distribution - for instance, what fraction of products fall within spec.", args: ARGS_NORM_DIST, examples: EXAMPLES_NORM_DIST },
    FnInfo { name: "NORM.INV", category: 9, description: "Returns the inverse of the normal CDF - the value at a given cumulative probability. Use it to find percentile values for any normal distribution.", args: ARGS_NORM_INV, examples: EXAMPLES_NORM_INV },
    FnInfo { name: "NORM.S.DIST", category: 9, description: "Returns the standard normal distribution probability (mean=0, standard deviation=1). Use it for z-table lookups - finding the probability that a standard normal variable is at most z.", args: ARGS_NORM_S_DIST, examples: EXAMPLES_NORM_S_DIST },
    FnInfo { name: "NORM.S.INV", category: 9, description: "Returns the inverse of the standard normal CDF - the z-score for a given cumulative probability. Use it to find critical z-values for confidence intervals and hypothesis tests.", args: ARGS_NORM_S_INV, examples: EXAMPLES_NORM_S_INV },
    FnInfo { name: "NORMDIST", category: 11, description: "Compatibility name for NORM.DIST. Prefer NORM.DIST in new formulas.", args: ARGS_NORMDIST, examples: EXAMPLES_NORMDIST },
    FnInfo { name: "NORMINV", category: 11, description: "Compatibility name for NORM.INV. Prefer NORM.INV in new formulas.", args: ARGS_NORMINV, examples: EXAMPLES_NORMINV },
    FnInfo { name: "NORMSDIST", category: 11, description: "Compatibility name for NORM.S.DIST (cumulative form). Prefer NORM.S.DIST in new formulas.", args: ARGS_NORMSDIST, examples: EXAMPLES_NORMSDIST },
    FnInfo { name: "NORMSINV", category: 11, description: "Compatibility name for NORM.S.INV. Prefer NORM.S.INV in new formulas.", args: ARGS_NORMSINV, examples: EXAMPLES_NORMSINV },
    FnInfo { name: "NOT", category: 6, description: "Reverses a logical value - TRUE becomes FALSE and FALSE becomes TRUE.", args: ARGS_NOT, examples: EXAMPLES_NOT },
    FnInfo { name: "NOW", category: 2, description: "Returns the current date and time as a date-time serial number, recalculating on every worksheet change.", args: ARGS_NOW, examples: EXAMPLES_NOW },
    FnInfo { name: "NPER", category: 4, description: "Returns the number of periods required to pay off a loan given a constant payment and interest rate. Use it to answer \"how many months until this loan is paid off?\" for any fixed-rate loan.", args: ARGS_NPER, examples: EXAMPLES_NPER },
    FnInfo { name: "NPV", category: 4, description: "Calculates the Net Present Value of a series of future cash flows discounted at a given rate. Use it to evaluate whether an investment creates value - if NPV is positive, the project earns more than the required rate. Note that the first cash flow is assumed to occur one period from now.", args: ARGS_NPV, examples: EXAMPLES_NPV },
    FnInfo { name: "NUMBERVALUE", category: 10, description: "Converts a number stored as text to an actual number, letting you specify the decimal and thousands separators. Use it when importing data from locales that use commas as decimal separators.", args: ARGS_NUMBERVALUE, examples: EXAMPLES_NUMBERVALUE },
    FnInfo { name: "OCT2BIN", category: 3, description: "Converts an octal number to binary. Use it in computing contexts where you need to inspect the bits of an octal value.", args: ARGS_OCT2BIN, examples: EXAMPLES_OCT2BIN },
    FnInfo { name: "OCT2DEC", category: 3, description: "Converts an octal number to decimal. Use it when working with Unix permissions (e.g., \"755\") or other octal-notated values that you need to calculate with.", args: ARGS_OCT2DEC, examples: EXAMPLES_OCT2DEC },
    FnInfo { name: "OCT2HEX", category: 3, description: "Converts an octal number to hexadecimal. A utility for moving between number systems when both appear in the same data.", args: ARGS_OCT2HEX, examples: EXAMPLES_OCT2HEX },
    FnInfo { name: "ODD", category: 8, description: "Rounds a number up to the nearest odd integer. Use it when you need to ensure a value is odd - for example, certain packaging, layout, or algorithm requirements.", args: ARGS_ODD, examples: EXAMPLES_ODD },
    FnInfo { name: "ODDFPRICE", category: 4, description: "Returns the price per $100 face value of a security whose first period is odd, meaning the first coupon covers a shorter or longer span than the regular ones. Use it for bonds issued between coupon dates, where PRICE would misstate the value.", args: ARGS_ODDFPRICE, examples: EXAMPLES_ODDFPRICE },
    FnInfo { name: "ODDFYIELD", category: 4, description: "Returns the annual yield of a security whose first period is odd, meaning the first coupon covers a shorter or longer span than the regular ones. It is the inverse of ODDFPRICE: the yield at which the bond's cash flows discount back to pr.", args: ARGS_ODDFYIELD, examples: EXAMPLES_ODDFYIELD },
    FnInfo { name: "ODDLPRICE", category: 4, description: "Returns the price per $100 face value of a security whose last period is odd, meaning the final coupon covers a shorter or longer span than the regular ones. Use it for bonds that mature between coupon dates, where PRICE would misstate the value.", args: ARGS_ODDLPRICE, examples: EXAMPLES_ODDLPRICE },
    FnInfo { name: "ODDLYIELD", category: 4, description: "Returns the annual yield of a security whose last period is odd, meaning the final coupon covers a shorter or longer span than the regular ones. It is the inverse of ODDLPRICE: the yield implied by buying the bond at pr and holding it to maturity.", args: ARGS_ODDLYIELD, examples: EXAMPLES_ODDLYIELD },
    FnInfo { name: "OFFSET", category: 7, description: "Returns a reference shifted a specified number of rows and columns from a starting cell, with an optional width and height. Use it to build dynamic ranges whose size or position changes based on inputs - for instance, a rolling 12-month window.", args: ARGS_OFFSET, examples: EXAMPLES_OFFSET },
    FnInfo { name: "OR", category: 6, description: "Returns TRUE if any of its arguments evaluates to TRUE, FALSE only if all are FALSE. Use it to check whether at least one of several conditions holds - for example, flagging rows that belong to any of a set of categories.", args: ARGS_OR, examples: EXAMPLES_OR },
    FnInfo { name: "PDURATION", category: 4, description: "Returns the number of periods required for an investment to reach a target value at a given interest rate. Use it to answer \"how long will it take for my investment to double?\" at a given return rate.", args: ARGS_PDURATION, examples: EXAMPLES_PDURATION },
    FnInfo { name: "PEARSON", category: 9, description: "Returns the Pearson product-moment correlation coefficient between two datasets. Functionally identical to CORREL - use either one to measure the linear relationship between two variables.", args: ARGS_PEARSON, examples: EXAMPLES_PEARSON },
    FnInfo { name: "PERCENTILE", category: 11, description: "Compatibility name for PERCENTILE.INC. Prefer PERCENTILE.INC in new formulas.", args: ARGS_PERCENTILE, examples: EXAMPLES_PERCENTILE },
    FnInfo { name: "PERCENTILE.EXC", category: 9, description: "Returns the k-th percentile of a dataset, excluding the 0th and 100th percentiles. More conservative than PERCENTILE.INC for boundary values.", args: ARGS_PERCENTILE_EXC, examples: EXAMPLES_PERCENTILE_EXC },
    FnInfo { name: "PERCENTILE.INC", category: 9, description: "Returns the k-th percentile of a dataset, including the 0th (minimum) and 100th (maximum) percentiles.", args: ARGS_PERCENTILE_INC, examples: EXAMPLES_PERCENTILE_INC },
    FnInfo { name: "PERCENTOF", category: 8, description: "Returns the share a subset represents of a whole, equivalent to =SUM(data_subset)/SUM(data_all). Mostly used inside GROUPBY and PIVOTBY. The result is a fraction, so format the cell as a percentage.", args: ARGS_PERCENTOF, examples: EXAMPLES_PERCENTOF },
    FnInfo { name: "PERCENTRANK", category: 11, description: "Compatibility name for PERCENTRANK.INC. Prefer PERCENTRANK.INC in new formulas.", args: ARGS_PERCENTRANK, examples: EXAMPLES_PERCENTRANK },
    FnInfo { name: "PERCENTRANK.EXC", category: 9, description: "Returns the rank of a value as a percentage of the dataset, excluding 0% and 100%.", args: ARGS_PERCENTRANK_EXC, examples: EXAMPLES_PERCENTRANK_EXC },
    FnInfo { name: "PERCENTRANK.INC", category: 9, description: "Returns the rank of a value as a percentage (0% to 100%) of the dataset.", args: ARGS_PERCENTRANK_INC, examples: EXAMPLES_PERCENTRANK_INC },
    FnInfo { name: "PERMUT", category: 9, description: "Returns the number of ordered arrangements (permutations) of a given number of objects chosen from a set, without repetition.", args: ARGS_PERMUT, examples: EXAMPLES_PERMUT },
    FnInfo { name: "PERMUTATIONA", category: 9, description: "Returns the number of ordered arrangements with repetition allowed — each object can be chosen more than once.", args: ARGS_PERMUTATIONA, examples: EXAMPLES_PERMUTATIONA },
    FnInfo { name: "PHI", category: 9, description: "Returns the value of the standard normal probability density function at a given z-value. Use it in mathematical and statistical derivations where the normal PDF is needed directly.", args: ARGS_PHI, examples: EXAMPLES_PHI },
    FnInfo { name: "PI", category: 8, description: "Returns the mathematical constant π (approximately 3.14159265358979). Use it in any formula involving circles, angles, or trigonometry where π is needed.", args: ARGS_PI, examples: EXAMPLES_PI },
    FnInfo { name: "PMT", category: 4, description: "Calculates the fixed periodic payment required to fully amortize a loan at a constant interest rate. Use it to determine monthly mortgage or car loan payments before committing to a loan.", args: ARGS_PMT, examples: EXAMPLES_PMT },
    FnInfo { name: "POISSON", category: 11, description: "Compatibility name for POISSON.DIST. Prefer POISSON.DIST in new formulas.", args: ARGS_POISSON, examples: EXAMPLES_POISSON },
    FnInfo { name: "POISSON.DIST", category: 9, description: "Returns the Poisson distribution probability for a given number of events and average rate. Use it to model the probability of a count of rare, independent events - customer arrivals, server requests, or defects per unit.", args: ARGS_POISSON_DIST, examples: EXAMPLES_POISSON_DIST },
    FnInfo { name: "POWER", category: 8, description: "Returns a number raised to a given power - equivalent to the ^ operator but sometimes clearer in complex formulas. Use it for any exponentiation: squaring values, computing compound growth, or applying a known power law.", args: ARGS_POWER, examples: EXAMPLES_POWER },
    FnInfo { name: "PPMT", category: 4, description: "Returns the principal portion of a specific loan payment. Use it alongside IPMT to understand how much of a given payment reduces the outstanding balance.", args: ARGS_PPMT, examples: EXAMPLES_PPMT },
    FnInfo { name: "PRICE", category: 4, description: "Returns the price per $100 face value of a security that pays periodic interest. Use it to value a coupon bond at a given yield: the price comes out above 100 when the coupon beats the yield, and below when it trails.", args: ARGS_PRICE, examples: EXAMPLES_PRICE },
    FnInfo { name: "PRICEDISC", category: 4, description: "Returns the price per $100 face value of a discounted security (one that pays no coupon and is sold below its redemption value).", args: ARGS_PRICEDISC, examples: EXAMPLES_PRICEDISC },
    FnInfo { name: "PRICEMAT", category: 4, description: "Returns the price per $100 face value of a security that pays interest only at maturity rather than periodically.", args: ARGS_PRICEMAT, examples: EXAMPLES_PRICEMAT },
    FnInfo { name: "PROB", category: 9, description: "Returns the probability that a value in x_range falls within a specified interval, given a set of discrete probability weights.", args: ARGS_PROB, examples: EXAMPLES_PROB },
    FnInfo { name: "PRODUCT", category: 8, description: "Multiplies all numbers in a list together and returns the result. Use it to find the product of a range - for instance, computing compound growth over multiple periods by multiplying a series of growth factors.", args: ARGS_PRODUCT, examples: EXAMPLES_PRODUCT },
    FnInfo { name: "PROPER", category: 10, description: "Capitalizes the first letter of each word in a text string and lowercases the rest. Use it to standardize names and titles that arrived in inconsistent case - all-caps, all-lowercase, or random mixed case.", args: ARGS_PROPER, examples: EXAMPLES_PROPER },
    FnInfo { name: "PV", category: 4, description: "Returns the present value of a series of future payments discounted at a constant rate. Use it to answer \"what is a stream of future payments worth today?\" - for loan valuations, annuity pricing, or lease analysis.", args: ARGS_PV, examples: EXAMPLES_PV },
    FnInfo { name: "QUARTILE", category: 11, description: "Compatibility name for QUARTILE.INC. Prefer QUARTILE.INC in new formulas.", args: ARGS_QUARTILE, examples: EXAMPLES_QUARTILE },
    FnInfo { name: "QUARTILE.EXC", category: 9, description: "Returns the specified quartile of a dataset, excluding the 0th and 4th quartiles (min and max).", args: ARGS_QUARTILE_EXC, examples: EXAMPLES_QUARTILE_EXC },
    FnInfo { name: "QUARTILE.INC", category: 9, description: "Returns the specified quartile of a dataset, including min (0) and max (4).", args: ARGS_QUARTILE_INC, examples: EXAMPLES_QUARTILE_INC },
    FnInfo { name: "QUOTIENT", category: 8, description: "Returns the integer portion of a division result, discarding the remainder. Use it when you only want the whole-number quotient without dealing with decimals.", args: ARGS_QUOTIENT, examples: EXAMPLES_QUOTIENT },
    FnInfo { name: "RADIANS", category: 8, description: "Converts an angle from degrees to radians. Use it before passing degree values to trigonometric functions (SIN, COS, TAN), which expect radians.", args: ARGS_RADIANS, examples: EXAMPLES_RADIANS },
    FnInfo { name: "RAND", category: 8, description: "Returns a random number between 0 (inclusive) and 1 (exclusive), recalculated on every worksheet change. Use it to generate random values for simulations or random sampling.", args: ARGS_RAND, examples: EXAMPLES_RAND },
    FnInfo { name: "RANDARRAY", category: 8, description: "Returns a two-dimensional array of random numbers between specified minimum and maximum values. Use it to fill a range with random data for simulations or testing - all values generated at once with a single formula.", args: ARGS_RANDARRAY, examples: EXAMPLES_RANDARRAY },
    FnInfo { name: "RANDBETWEEN", category: 8, description: "Returns a random integer between two specified values (inclusive), recalculated on every change. Use it to simulate dice rolls, random assignment, or integer random sampling.", args: ARGS_RANDBETWEEN, examples: EXAMPLES_RANDBETWEEN },
    FnInfo { name: "RANK", category: 11, description: "Compatibility name for RANK.EQ. Prefer RANK.EQ in new formulas.", args: ARGS_RANK, examples: EXAMPLES_RANK },
    FnInfo { name: "RANK.AVG", category: 9, description: "Returns the rank of a number within a list, averaging the rank when ties occur. Use it for fair ranking where you want tied values to share the average of their positions rather than one getting an arbitrary advantage.", args: ARGS_RANK_AVG, examples: EXAMPLES_RANK_AVG },
    FnInfo { name: "RANK.EQ", category: 9, description: "Returns the rank of a number within a list; all tied values receive the top rank in the group. Use it for traditional ranking where tied values claim the same (highest) position in the tie.", args: ARGS_RANK_EQ, examples: EXAMPLES_RANK_EQ },
    FnInfo { name: "RATE", category: 4, description: "Calculates the periodic interest rate of an annuity given the number of periods, payment amount, and present value. Use it to determine the implied interest rate on a loan when you know the payment schedule.", args: ARGS_RATE, examples: EXAMPLES_RATE },
    FnInfo { name: "RECEIVED", category: 4, description: "Returns the total amount received at maturity for a fully invested security — the original investment grown by the discount rate over the holding period.", args: ARGS_RECEIVED, examples: EXAMPLES_RECEIVED },
    FnInfo { name: "REDUCE", category: 6, description: "Applies a LAMBDA iteratively over an array to accumulate a single result, returning only the final value. Use it to build custom aggregations - like summing only values above a threshold - that no built-in aggregate handles.", args: ARGS_REDUCE, examples: EXAMPLES_REDUCE },
    FnInfo { name: "REGEXEXTRACT", category: 10, description: "Extracts the first substring that matches a regular expression pattern from a text string. Use it to pull structured data out of free-form text - phone numbers, postal codes, dates - without complex nested formulas.", args: ARGS_REGEXEXTRACT, examples: EXAMPLES_REGEXEXTRACT },
    FnInfo { name: "REGEXREPLACE", category: 10, description: "Replaces substrings that match a regular expression pattern with a replacement string. Use it for advanced find-and-replace operations that plain SUBSTITUTE can't handle - removing all punctuation, replacing multiple patterns at once, or manipulating structured text.", args: ARGS_REGEXREPLACE, examples: EXAMPLES_REGEXREPLACE },
    FnInfo { name: "REGEXTEST", category: 10, description: "Returns TRUE if a text string contains a match for a regular expression pattern. Use it to validate data formats - checking whether a cell holds a valid email, phone number, or date pattern - without extracting the value.", args: ARGS_REGEXTEST, examples: EXAMPLES_REGEXTEST },
    FnInfo { name: "REPLACE", category: 10, description: "Replaces a specified number of characters at a given position in a text string with a new string. Use it when you know the exact position of what you want to replace - updating a fixed-format code field or inserting a character at a known offset.", args: ARGS_REPLACE, examples: EXAMPLES_REPLACE },
    FnInfo { name: "REPLACEB", category: 10, description: "Replaces part of a text string with another string. Equivalent to REPLACE; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_REPLACEB, examples: EXAMPLES_REPLACEB },
    FnInfo { name: "REPT", category: 10, description: "Repeats a text string a specified number of times. Use it to build simple in-cell bar charts, pad strings to a fixed width, or create repeated separator patterns inside a formula.", args: ARGS_REPT, examples: EXAMPLES_REPT },
    FnInfo { name: "RIGHT", category: 10, description: "Returns the specified number of characters from the end of a text string. Use it to extract a suffix - the last four digits of an account number, a file extension, or a trailing code.", args: ARGS_RIGHT, examples: EXAMPLES_RIGHT },
    FnInfo { name: "RIGHTB", category: 10, description: "Returns the last characters of a text string. Equivalent to RIGHT; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_RIGHTB, examples: EXAMPLES_RIGHTB },
    FnInfo { name: "ROMAN", category: 8, description: "Converts an Arabic number to Roman numeral notation, returned as text. Use it to format numbers in classical style for titles, outlines, or documents where Roman numerals are conventional.", args: ARGS_ROMAN, examples: EXAMPLES_ROMAN },
    FnInfo { name: "ROUND", category: 8, description: "Rounds a number to a specified number of decimal places, using standard rounding (≥0.5 rounds up). Use it to control precision in financial totals, measurements, or any calculated value shown to users.", args: ARGS_ROUND, examples: EXAMPLES_ROUND },
    FnInfo { name: "ROUNDDOWN", category: 8, description: "Rounds a number toward zero to a specified number of decimal places - always rounding down regardless of the digit that follows. Use it when you always want the more conservative value.", args: ARGS_ROUNDDOWN, examples: EXAMPLES_ROUNDDOWN },
    FnInfo { name: "ROUNDUP", category: 8, description: "Rounds a number away from zero to a specified number of decimal places - always rounding up regardless of the digit that follows. Use it when you always want to round conservatively upward.", args: ARGS_ROUNDUP, examples: EXAMPLES_ROUNDUP },
    FnInfo { name: "ROW", category: 7, description: "Returns the row number of a reference (or the current cell if no reference is given). Use it to generate row-number sequences, add a row-number column, or control array formula behavior.", args: ARGS_ROW, examples: EXAMPLES_ROW },
    FnInfo { name: "ROWS", category: 7, description: "Returns the number of rows in a range or array. Use it to find the height of a dynamic range, or when you need to loop over all rows in a computed result.", args: ARGS_ROWS, examples: EXAMPLES_ROWS },
    FnInfo { name: "RRI", category: 4, description: "Returns the equivalent interest rate needed to grow an investment from a present value to a future value over a number of periods. Use it to calculate a Compound Annual Growth Rate (CAGR).", args: ARGS_RRI, examples: EXAMPLES_RRI },
    FnInfo { name: "RSQ", category: 9, description: "Returns the square of the Pearson correlation coefficient (R²) - the proportion of variance in y explained by x. Use it to evaluate how well a linear regression fits your data; R²=1 means a perfect fit.", args: ARGS_RSQ, examples: EXAMPLES_RSQ },
    FnInfo { name: "SCAN", category: 6, description: "Like REDUCE, but returns an array showing the accumulated value after each step rather than just the final result. Use it to create running totals or cumulative calculations where you want to see every intermediate value.", args: ARGS_SCAN, examples: EXAMPLES_SCAN },
    FnInfo { name: "SEARCH", category: 10, description: "Returns the position of one text string within another, case-insensitively, with support for the wildcards ? (any single character) and * (any sequence). Use it for flexible substring searches when the exact capitalization of the target may vary.", args: ARGS_SEARCH, examples: EXAMPLES_SEARCH },
    FnInfo { name: "SEARCHB", category: 10, description: "Finds the position of one text string within another, case-insensitively, with support for the wildcards ? and *. Equivalent to SEARCH; provided for compatibility with double-byte (East Asian) locales.", args: ARGS_SEARCHB, examples: EXAMPLES_SEARCHB },
    FnInfo { name: "SEC", category: 8, description: "Returns the secant of an angle in radians (1 divided by cosine). A trigonometric function used in geometry and physics.", args: ARGS_SEC, examples: EXAMPLES_SEC },
    FnInfo { name: "SECH", category: 8, description: "Returns the hyperbolic secant of a number. Used in advanced mathematical and physical analysis.", args: ARGS_SECH, examples: EXAMPLES_SECH },
    FnInfo { name: "SECOND", category: 2, description: "Extracts the seconds component (0–59) from a time value. Useful for precise time analysis - for example, checking whether a process completed within an expected number of seconds.", args: ARGS_SECOND, examples: EXAMPLES_SECOND },
    FnInfo { name: "SEQUENCE", category: 8, description: "Generates a two-dimensional array of sequential numbers with a specified start and step. Use it to fill a range with a number series without dragging or entering values manually.", args: ARGS_SEQUENCE, examples: EXAMPLES_SEQUENCE },
    FnInfo { name: "SERIESSUM", category: 8, description: "Returns the sum of a power series: Σ aᵢ × x^(n+m×i). Use it in engineering and mathematics to evaluate polynomial approximations of functions.", args: ARGS_SERIESSUM, examples: EXAMPLES_SERIESSUM },
    FnInfo { name: "SHEET", category: 5, description: "Returns the sheet number of a reference or the current sheet if no argument is given. Use it to identify which sheet a reference belongs to or to build formulas that react to their position in the workbook.", args: ARGS_SHEET, examples: EXAMPLES_SHEET },
    FnInfo { name: "SHEETS", category: 5, description: "Returns the total number of sheets in a workbook, or the number of sheets covered by a 3D reference. Use it to build dynamic formulas that adapt when sheets are added or removed.", args: ARGS_SHEETS, examples: EXAMPLES_SHEETS },
    FnInfo { name: "SIGN", category: 8, description: "Returns 1 if a number is positive, −1 if negative, and 0 if zero. Use it to determine the direction of a value without caring about its magnitude - for instance, to check whether a change is an increase or decrease.", args: ARGS_SIGN, examples: EXAMPLES_SIGN },
    FnInfo { name: "SIN", category: 8, description: "Returns the sine of an angle given in radians. Core trigonometric function used in geometry, physics, signal processing, and engineering.", args: ARGS_SIN, examples: EXAMPLES_SIN },
    FnInfo { name: "SINH", category: 8, description: "Returns the hyperbolic sine of a number. Used in engineering and physics - for instance, in calculations involving hanging cables (catenary) and heat transfer.", args: ARGS_SINH, examples: EXAMPLES_SINH },
    FnInfo { name: "SKEW", category: 9, description: "Returns the skewness of a distribution - a measure of asymmetry around the mean. Positive skew means a longer right tail; negative means a longer left tail. Use it to check whether data is approximately symmetric before applying methods that assume normality.", args: ARGS_SKEW, examples: EXAMPLES_SKEW },
    FnInfo { name: "SKEW.P", category: 9, description: "Returns the population skewness, dividing by n instead of n−1. Use it when your data represents the entire population rather than a sample.", args: ARGS_SKEW_P, examples: EXAMPLES_SKEW_P },
    FnInfo { name: "SLN", category: 4, description: "Returns the straight-line depreciation of an asset for one period. Use it when accounting rules require equal depreciation charges every year over the asset's useful life.", args: ARGS_SLN, examples: EXAMPLES_SLN },
    FnInfo { name: "SLOPE", category: 9, description: "Returns the slope of the linear regression line through a set of data points - how much y changes for each unit increase in x. Use it with INTERCEPT to build a simple linear model for prediction or trend analysis.", args: ARGS_SLOPE, examples: EXAMPLES_SLOPE },
    FnInfo { name: "SMALL", category: 9, description: "Returns the k-th smallest value in a dataset. Use it to find bottom-N values - the second-lowest, third-cheapest - without sorting the data.", args: ARGS_SMALL, examples: EXAMPLES_SMALL },
    FnInfo { name: "SORT", category: 7, description: "Returns a sorted copy of an array based on one or more columns, in ascending or descending order. Use it to present data in order without disturbing the source - the result spills automatically and updates as data changes.", args: ARGS_SORT, examples: EXAMPLES_SORT },
    FnInfo { name: "SORTBY", category: 7, description: "Sorts an array by the values in one or more external arrays rather than by its own columns. Use it to sort one list based on the order defined in a separate related list.", args: ARGS_SORTBY, examples: EXAMPLES_SORTBY },
    FnInfo { name: "SQRT", category: 8, description: "Returns the positive square root of a number. Use it whenever square roots appear in formulas - distance calculations, statistical formulas, geometry.", args: ARGS_SQRT, examples: EXAMPLES_SQRT },
    FnInfo { name: "SQRTPI", category: 8, description: "Returns the square root of (number × π). Useful in probability and statistics - particularly for formulas derived from the normal distribution.", args: ARGS_SQRTPI, examples: EXAMPLES_SQRTPI },
    FnInfo { name: "STANDARDIZE", category: 9, description: "Returns the standardized (z-score) equivalent of a value: (x − mean) / standard_deviation. Use it to convert raw values to standard deviations from the mean for comparison across different scales or distributions.", args: ARGS_STANDARDIZE, examples: EXAMPLES_STANDARDIZE },
    FnInfo { name: "STDEV", category: 9, description: "Estimates standard deviation based on a sample, ignoring text and logical values. Equivalent to STDEV.S.", args: ARGS_STDEV, examples: EXAMPLES_STDEV },
    FnInfo { name: "STDEV.P", category: 9, description: "Returns the population standard deviation (divides by n). Use it when your values represent the entire population and you want the exact spread of that population.", args: ARGS_STDEV_P, examples: EXAMPLES_STDEV_P },
    FnInfo { name: "STDEV.S", category: 9, description: "Returns the sample standard deviation (divides by n−1). The most common standard deviation function - use it when your data is a sample from a larger population and you want an unbiased estimate of the population spread.", args: ARGS_STDEV_S, examples: EXAMPLES_STDEV_S },
    FnInfo { name: "STDEVA", category: 9, description: "Like STDEV.S but includes text (as 0) and logical values in the calculation. Use it when your range has mixed types and non-numeric entries should contribute to the spread.", args: ARGS_STDEVA, examples: EXAMPLES_STDEVA },
    FnInfo { name: "STDEVP", category: 11, description: "Compatibility name for STDEV.P. Prefer STDEV.P in new formulas.", args: ARGS_STDEVP, examples: EXAMPLES_STDEVP },
    FnInfo { name: "STDEVPA", category: 9, description: "Like STDEV.P but includes text and logical values. Use it for population standard deviation over a mixed-type range.", args: ARGS_STDEVPA, examples: EXAMPLES_STDEVPA },
    FnInfo { name: "STEYX", category: 9, description: "Returns the standard error of the predicted y values in a linear regression - a measure of how accurate the regression line's predictions are on average. Use it to gauge the precision of your linear model.", args: ARGS_STEYX, examples: EXAMPLES_STEYX },
    FnInfo { name: "SUBSTITUTE", category: 10, description: "Replaces all occurrences (or a specific occurrence) of a substring within a text string. Use it for formula-driven find-and-replace when you don't know the position - replacing spaces with underscores, removing unwanted characters, or swapping out a code value.", args: ARGS_SUBSTITUTE, examples: EXAMPLES_SUBSTITUTE },
    FnInfo { name: "SUBTOTAL", category: 8, description: "Returns a subtotal of a list using any of 11 aggregation functions (SUM, AVERAGE, COUNT, etc.), and can ignore hidden rows. Use it in filtered tables so that your aggregate updates to reflect only the visible data - unlike SUM, which always includes hidden rows.", args: ARGS_SUBTOTAL, examples: EXAMPLES_SUBTOTAL },
    FnInfo { name: "SUM", category: 8, description: "Adds all numbers in a range together and returns the total. The most-used function in Excel - use it to total a column of sales, sum expenses, or add up any list of numbers.", args: ARGS_SUM, examples: EXAMPLES_SUM },
    FnInfo { name: "SUMIF", category: 8, description: "Adds values in a range that meet a single condition. Use it to total a specific category - for instance, summing sales for the \"West\" region only, or summing amounts above a threshold.", args: ARGS_SUMIF, examples: EXAMPLES_SUMIF },
    FnInfo { name: "SUMIFS", category: 8, description: "Adds values in a range that meet multiple conditions simultaneously. Use it like SUMIF but with several filters at once - for example, sales in the West region for a specific product and month.", args: ARGS_SUMIFS, examples: EXAMPLES_SUMIFS },
    FnInfo { name: "SUMPRODUCT", category: 8, description: "Multiplies corresponding elements in two or more arrays, then sums all the products. Use it for weighted averages, multi-criteria conditional sums without SUMIFS, or any calculation that involves pairing and aggregating two lists.", args: ARGS_SUMPRODUCT, examples: EXAMPLES_SUMPRODUCT },
    FnInfo { name: "SUMSQ", category: 8, description: "Returns the sum of the squares of its arguments. Use it in statistics and engineering - for instance, when computing the sum of squared errors or the squared magnitude of a vector.", args: ARGS_SUMSQ, examples: EXAMPLES_SUMSQ },
    FnInfo { name: "SUMX2MY2", category: 8, description: "Returns the sum of differences of squares of corresponding values in two arrays: Σ(x²−y²). Used in specialized mathematical and physics calculations.", args: ARGS_SUMX2MY2, examples: EXAMPLES_SUMX2MY2 },
    FnInfo { name: "SUMX2PY2", category: 8, description: "Returns the sum of sums of squares of corresponding values in two arrays: Σ(x²+y²). Useful for computing the sum of squared magnitudes of paired values.", args: ARGS_SUMX2PY2, examples: EXAMPLES_SUMX2PY2 },
    FnInfo { name: "SUMXMY2", category: 8, description: "Returns the sum of squared differences of corresponding values in two arrays: Σ(x−y)². Use it to compute the total squared error between two sets of values - for example, between predictions and actuals.", args: ARGS_SUMXMY2, examples: EXAMPLES_SUMXMY2 },
    FnInfo { name: "SWITCH", category: 6, description: "Compares an expression against a list of values and returns the result paired with the first match. Use it instead of nested IFs when you are matching a single value against several exact cases - like translating a status code into a readable label.", args: ARGS_SWITCH, examples: EXAMPLES_SWITCH },
    FnInfo { name: "SYD", category: 4, description: "Returns the sum-of-years'-digits depreciation for a specific period - a method that allocates more depreciation to early years and less to later ones. Use it when accelerated depreciation is required but double-declining balance is too aggressive.", args: ARGS_SYD, examples: EXAMPLES_SYD },
    FnInfo { name: "T", category: 10, description: "Returns the text value in a cell, or an empty string if the cell doesn't contain text. Use it as a type gate to pass only text values through a formula while silently converting numbers and other types to an empty string.", args: ARGS_T, examples: EXAMPLES_T },
    FnInfo { name: "T.DIST", category: 9, description: "Returns the Student's t-distribution probability (left-tailed CDF or PDF). Use it in hypothesis testing for small samples when the population standard deviation is unknown.", args: ARGS_T_DIST, examples: EXAMPLES_T_DIST },
    FnInfo { name: "T.DIST.2T", category: 9, description: "Returns the two-tailed t-distribution probability for a given t-statistic. Use it for two-tailed t-tests - when you're testing whether a difference is non-zero in either direction.", args: ARGS_T_DIST_2T, examples: EXAMPLES_T_DIST_2T },
    FnInfo { name: "T.DIST.RT", category: 9, description: "Returns the right-tailed t-distribution probability. Use it for one-tailed t-tests where you're testing whether a value is greater than a null hypothesis value.", args: ARGS_T_DIST_RT, examples: EXAMPLES_T_DIST_RT },
    FnInfo { name: "T.INV", category: 9, description: "Returns the inverse of the left-tailed t-distribution - the t-value at a given probability. Use it to find critical values for one-tailed tests or to construct confidence intervals.", args: ARGS_T_INV, examples: EXAMPLES_T_INV },
    FnInfo { name: "T.INV.2T", category: 9, description: "Returns the inverse of the two-tailed t-distribution. Use it to find the critical t-value for a two-tailed hypothesis test at a given significance level.", args: ARGS_T_INV_2T, examples: EXAMPLES_T_INV_2T },
    FnInfo { name: "T.TEST", category: 9, description: "Returns the p-value for a Student's t-test comparing two datasets. Use it to determine whether the difference in means between two groups is statistically significant.", args: ARGS_T_TEST, examples: EXAMPLES_T_TEST },
    FnInfo { name: "TAKE", category: 7, description: "Returns a specified number of rows or columns from the start or end of an array. Use it to grab the top N or bottom N rows from a dataset - for instance, to show the five most recent entries.", args: ARGS_TAKE, examples: EXAMPLES_TAKE },
    FnInfo { name: "TAN", category: 8, description: "Returns the tangent of an angle given in radians. Use it in geometry and physics for slope calculations, angle problems, and wave analysis.", args: ARGS_TAN, examples: EXAMPLES_TAN },
    FnInfo { name: "TANH", category: 8, description: "Returns the hyperbolic tangent of a number, always between −1 and 1. Used in engineering, statistics, and as a smooth sigmoid-like function in mathematical models.", args: ARGS_TANH, examples: EXAMPLES_TANH },
    FnInfo { name: "TBILLEQ", category: 4, description: "Returns the bond-equivalent yield of a Treasury bill. Use it to compare a T-bill's return to coupon-bearing bonds on a consistent annual-yield basis.", args: ARGS_TBILLEQ, examples: EXAMPLES_TBILLEQ },
    FnInfo { name: "TBILLPRICE", category: 4, description: "Returns the price per $100 face value of a Treasury bill. Use it to calculate what you pay today for a T-bill given its discount rate and dates.", args: ARGS_TBILLPRICE, examples: EXAMPLES_TBILLPRICE },
    FnInfo { name: "TBILLYIELD", category: 4, description: "Returns the yield of a Treasury bill given its price and dates. Use it to find the return on a T-bill you already hold or are evaluating.", args: ARGS_TBILLYIELD, examples: EXAMPLES_TBILLYIELD },
    FnInfo { name: "TDIST", category: 11, description: "Compatibility name for T.DIST.RT or T.DIST.2T. Prefer T.DIST.RT or T.DIST.2T in new formulas.", args: ARGS_TDIST, examples: EXAMPLES_TDIST },
    FnInfo { name: "TEXT", category: 10, description: "Formats a number as text using a custom number-format code. Use it to embed a formatted number inside a text string - for example, to display a date or currency amount with the formatting intact when concatenating with other text.", args: ARGS_TEXT, examples: EXAMPLES_TEXT },
    FnInfo { name: "TEXTAFTER", category: 10, description: "Returns the text that occurs after a specified delimiter, with options to select which occurrence and how to handle a missing match. Use it to split text without knowing the character position - extracting the domain from an email address, for instance.", args: ARGS_TEXTAFTER, examples: EXAMPLES_TEXTAFTER },
    FnInfo { name: "TEXTBEFORE", category: 10, description: "Returns the text that occurs before a specified delimiter. The counterpart of TEXTAFTER - use it to extract the portion of a string that comes before a known separator.", args: ARGS_TEXTBEFORE, examples: EXAMPLES_TEXTBEFORE },
    FnInfo { name: "TEXTJOIN", category: 10, description: "Joins a range of text values with a specified delimiter, optionally skipping blank cells. Use it to build a comma-separated list, a readable sentence, or any delimited string from a column or row of values.", args: ARGS_TEXTJOIN, examples: EXAMPLES_TEXTJOIN },
    FnInfo { name: "TEXTSPLIT", category: 10, description: "Splits a text string into a two-dimensional array using row and/or column delimiters. Use it to parse delimited data - splitting a CSV line into separate columns or a multi-line block into rows - in a single formula that spills automatically.", args: ARGS_TEXTSPLIT, examples: EXAMPLES_TEXTSPLIT },
    FnInfo { name: "TIME", category: 2, description: "Creates a time value from separate hour, minute, and second numbers. Use it to assemble a time from components or to add a precise time increment to a date.", args: ARGS_TIME, examples: EXAMPLES_TIME },
    FnInfo { name: "TIMEVALUE", category: 2, description: "Converts a time stored as text (such as \"2:30 PM\") into a decimal fraction that Excel can calculate with. Use it when time values arrived as text strings after an import.", args: ARGS_TIMEVALUE, examples: EXAMPLES_TIMEVALUE },
    FnInfo { name: "TINV", category: 11, description: "Compatibility name for T.INV.2T. Prefer T.INV.2T in new formulas.", args: ARGS_TINV, examples: EXAMPLES_TINV },
    FnInfo { name: "TOCOL", category: 7, description: "Converts an array or range into a single column, optionally ignoring blanks or errors. Use it to flatten a two-dimensional table into a vertical list for further processing or deduplication.", args: ARGS_TOCOL, examples: EXAMPLES_TOCOL },
    FnInfo { name: "TODAY", category: 2, description: "Returns today's date (with no time component) and updates on every recalculation. Use it for age calculations, days-until-deadline formulas, or any formula that should always reflect the current date.", args: ARGS_TODAY, examples: EXAMPLES_TODAY },
    FnInfo { name: "TOROW", category: 7, description: "Converts an array or range into a single row, optionally ignoring blanks or errors. Use it to flatten a table into a horizontal list.", args: ARGS_TOROW, examples: EXAMPLES_TOROW },
    FnInfo { name: "TRANSPOSE", category: 7, description: "Rotates an array so that rows become columns and columns become rows. Use it to reorient data - for example, converting a vertical list of months into a horizontal header row, or vice versa.", args: ARGS_TRANSPOSE, examples: EXAMPLES_TRANSPOSE },
    FnInfo { name: "TREND", category: 9, description: "Returns predicted y-values along a linear trend fitted to existing data. The linear counterpart to GROWTH.", args: ARGS_TREND, examples: EXAMPLES_TREND },
    FnInfo { name: "TRIM", category: 10, description: "Removes leading and trailing spaces from a text string and collapses internal multiple spaces to single spaces. Use it to clean up data entered or imported with extra whitespace, which prevents correct matching, sorting, and lookups.", args: ARGS_TRIM, examples: EXAMPLES_TRIM },
    FnInfo { name: "TRIMMEAN", category: 9, description: "Returns the mean of the interior of a dataset after excluding a specified proportion of the most extreme values from both ends.", args: ARGS_TRIMMEAN, examples: EXAMPLES_TRIMMEAN },
    FnInfo { name: "TRIMRANGE", category: 7, description: "Trims rows and/or columns of empty cells from the edges of an array. Use it to remove trailing blanks from a dynamic spill result before passing it to another function that would be thrown off by extra empty rows.", args: ARGS_TRIMRANGE, examples: EXAMPLES_TRIMRANGE },
    FnInfo { name: "TRUE", category: 6, description: "Returns the logical value TRUE. Use it in formulas that require a literal TRUE as a function argument - for instance, when specifying cumulative probability in a distribution function.", args: ARGS_TRUE, examples: EXAMPLES_TRUE },
    FnInfo { name: "TRUNC", category: 8, description: "Removes the fractional part of a number, always rounding toward zero regardless of sign. Use it when you want to drop decimals without rounding - unlike INT, =TRUNC(-4.9) returns -4, not -5.", args: ARGS_TRUNC, examples: EXAMPLES_TRUNC },
    FnInfo { name: "TTEST", category: 11, description: "Compatibility name for T.TEST. Prefer T.TEST in new formulas.", args: ARGS_TTEST, examples: EXAMPLES_TTEST },
    FnInfo { name: "TYPE", category: 5, description: "Returns a number indicating the data type of a value: 1 for number, 2 for text, 4 for logical, 16 for error, 64 for array. Use it to write type-safe formulas or to diagnose unexpected data types in a cell.", args: ARGS_TYPE, examples: EXAMPLES_TYPE },
    FnInfo { name: "UNICHAR", category: 10, description: "Returns the Unicode character corresponding to a given code point. Use it to insert any Unicode character - symbols, accented letters, emojis - by their code number when you can't type them directly.", args: ARGS_UNICHAR, examples: EXAMPLES_UNICHAR },
    FnInfo { name: "UNICODE", category: 10, description: "Returns the Unicode code point of the first character in a text string. Use it alongside UNICHAR to inspect or transform individual Unicode characters.", args: ARGS_UNICODE, examples: EXAMPLES_UNICODE },
    FnInfo { name: "UNIQUE", category: 7, description: "Returns the distinct values from a list or table, removing duplicates. Use it to build a unique list of items - categories, customers, regions - that updates automatically as new data is added.", args: ARGS_UNIQUE, examples: EXAMPLES_UNIQUE },
    FnInfo { name: "UPPER", category: 10, description: "Converts all letters in a text string to uppercase. Use it to normalize text for display or comparison - ensuring all ticker symbols, country codes, or identifiers are consistently uppercase.", args: ARGS_UPPER, examples: EXAMPLES_UPPER },
    FnInfo { name: "VALUE", category: 10, description: "Converts a text string that looks like a number into an actual numeric value. Use it when numbers are stored as text - a common problem after imports - causing arithmetic to fail or sort incorrectly.", args: ARGS_VALUE, examples: EXAMPLES_VALUE },
    FnInfo { name: "VALUETOTEXT", category: 10, description: "Converts any value - including arrays, errors, and logical values - to its text representation in a concise or strict format. Use it to display or inspect a value as a string, especially for debugging or generating readable output from dynamic arrays.", args: ARGS_VALUETOTEXT, examples: EXAMPLES_VALUETOTEXT },
    FnInfo { name: "VAR", category: 11, description: "Compatibility name for VAR.S. Prefer VAR.S in new formulas.", args: ARGS_VAR, examples: EXAMPLES_VAR },
    FnInfo { name: "VAR.P", category: 9, description: "Returns the population variance (divides by n). Use it when your values are the entire population and you want the average squared deviation from the mean.", args: ARGS_VAR_P, examples: EXAMPLES_VAR_P },
    FnInfo { name: "VAR.S", category: 9, description: "Returns the sample variance (divides by n−1). The most common variance function - use it when your data is a sample from a larger population.", args: ARGS_VAR_S, examples: EXAMPLES_VAR_S },
    FnInfo { name: "VARA", category: 9, description: "Like VAR.S but includes text (as 0) and logical values. Use it when your range has mixed types and non-numeric entries should be counted.", args: ARGS_VARA, examples: EXAMPLES_VARA },
    FnInfo { name: "VARP", category: 11, description: "Compatibility name for VAR.P. Prefer VAR.P in new formulas.", args: ARGS_VARP, examples: EXAMPLES_VARP },
    FnInfo { name: "VARPA", category: 9, description: "Like VAR.P but includes text and logical values. Use it for population variance over a mixed-type range.", args: ARGS_VARPA, examples: EXAMPLES_VARPA },
    FnInfo { name: "VDB", category: 4, description: "Returns the depreciation of an asset over a span of periods using the variable declining balance method. Unlike DDB it covers a range rather than a single period, accepts partial periods, and by default switches to straight line once that writes off more.", args: ARGS_VDB, examples: EXAMPLES_VDB },
    FnInfo { name: "VLOOKUP", category: 7, description: "Searches for a value in the first column of a table and returns a value from another column in the same row. The classic lookup function - use it to join tables on a key, like finding a price for a product code. Note: XLOOKUP is more flexible for complex lookups.", args: ARGS_VLOOKUP, examples: EXAMPLES_VLOOKUP },
    FnInfo { name: "VSTACK", category: 7, description: "Combines multiple arrays or ranges one on top of the other (vertically) into a single array. Use it to concatenate tables that share the same column structure.", args: ARGS_VSTACK, examples: EXAMPLES_VSTACK },
    FnInfo { name: "WEEKDAY", category: 2, description: "Returns a number representing the day of the week for a given date, using a return_type you specify (e.g., 1 = Sunday through 7 = Saturday). Use it to highlight weekends, filter to specific days, or build conditional formatting rules.", args: ARGS_WEEKDAY, examples: EXAMPLES_WEEKDAY },
    FnInfo { name: "WEEKNUM", category: 2, description: "Returns the week number of the year (1–53) for a given date. Use it to group data by week or to calculate how many weeks into the year a date falls.", args: ARGS_WEEKNUM, examples: EXAMPLES_WEEKNUM },
    FnInfo { name: "WEIBULL", category: 11, description: "Compatibility name for WEIBULL.DIST. Prefer WEIBULL.DIST in new formulas.", args: ARGS_WEIBULL, examples: EXAMPLES_WEIBULL },
    FnInfo { name: "WEIBULL.DIST", category: 9, description: "Returns the Weibull distribution probability (CDF or PDF). Use it to model time-to-failure or reliability data - the Weibull distribution is widely used in engineering for survival and failure analysis.", args: ARGS_WEIBULL_DIST, examples: EXAMPLES_WEIBULL_DIST },
    FnInfo { name: "WORKDAY", category: 2, description: "Returns the date that is a specified number of working days before or after a start date, optionally skipping holidays. Use it to calculate delivery deadlines, response-time commitments, or any milestone defined in business days.", args: ARGS_WORKDAY, examples: EXAMPLES_WORKDAY },
    FnInfo { name: "WORKDAY.INTL", category: 2, description: "Like WORKDAY, but lets you define a custom weekend using a mask or preset code. Use it when your organization operates on a non-standard weekly schedule - for instance, a Friday–Saturday weekend.", args: ARGS_WORKDAY_INTL, examples: EXAMPLES_WORKDAY_INTL },
    FnInfo { name: "WRAPCOLS", category: 7, description: "Wraps a one-dimensional array into a multi-column layout of a specified row height. Use it to reflow a vertical list into a grid - for instance, turning 12 month names into a 3×4 block.", args: ARGS_WRAPCOLS, examples: EXAMPLES_WRAPCOLS },
    FnInfo { name: "WRAPROWS", category: 7, description: "Wraps a one-dimensional array into a multi-row layout of a specified width. The horizontal counterpart to WRAPCOLS - use it to arrange a list into rows of fixed length.", args: ARGS_WRAPROWS, examples: EXAMPLES_WRAPROWS },
    FnInfo { name: "XIRR", category: 4, description: "Calculates the Internal Rate of Return for a series of cash flows occurring on irregular (non-periodic) dates. Use it for real-world investment analysis where cash flows don't land on regular intervals.", args: ARGS_XIRR, examples: EXAMPLES_XIRR },
    FnInfo { name: "XLOOKUP", category: 7, description: "Searches for a value in a lookup array and returns the corresponding value from a result array, with options for match mode and search direction. Use it as the modern replacement for VLOOKUP and HLOOKUP - it can search in any direction, return multiple columns, and handle missing values gracefully.", args: ARGS_XLOOKUP, examples: EXAMPLES_XLOOKUP },
    FnInfo { name: "XMATCH", category: 7, description: "Searches for a value in an array and returns its position, with options for match type and search direction. Use it as a more capable replacement for MATCH - it supports wildcards, binary search, and reverse lookup.", args: ARGS_XMATCH, examples: EXAMPLES_XMATCH },
    FnInfo { name: "XNPV", category: 4, description: "Returns the Net Present Value of a series of cash flows at irregular dates, discounted at a specified rate. Use it when cash flows occur on specific but non-uniform dates - a more realistic alternative to NPV.", args: ARGS_XNPV, examples: EXAMPLES_XNPV },
    FnInfo { name: "XOR", category: 6, description: "Returns TRUE if an odd number of its arguments are TRUE (exclusive OR). Use it to detect whether exactly one of two conditions is met - for instance, when a record must have a start date or an end date but not both.", args: ARGS_XOR, examples: EXAMPLES_XOR },
    FnInfo { name: "YEAR", category: 2, description: "Extracts the four-digit year from a date value. Use it to group data by year, filter records to a specific year, or build year-over-year calculations.", args: ARGS_YEAR, examples: EXAMPLES_YEAR },
    FnInfo { name: "YEARFRAC", category: 2, description: "Returns the fraction of a year represented by the number of days between two dates, using a specified day-count basis. Use it for financial calculations such as accrued interest, partial-year proration, or annualized returns.", args: ARGS_YEARFRAC, examples: EXAMPLES_YEARFRAC },
    FnInfo { name: "YIELD", category: 4, description: "Returns the annual yield of a security that pays periodic interest, the return earned by holding a bond bought at a given price to maturity. It is the inverse of PRICE: the yield at which the bond's cash flows discount back to pr.", args: ARGS_YIELD, examples: EXAMPLES_YIELD },
    FnInfo { name: "YIELDDISC", category: 4, description: "Returns the annualised yield of a discounted security such as a Treasury bill.", args: ARGS_YIELDDISC, examples: EXAMPLES_YIELDDISC },
    FnInfo { name: "YIELDMAT", category: 4, description: "Returns the annual yield of a security that pays interest only at maturity.", args: ARGS_YIELDMAT, examples: EXAMPLES_YIELDMAT },
    FnInfo { name: "Z.TEST", category: 9, description: "Returns the one-tailed p-value of a z-test - the probability that the sample mean is at least as extreme as observed, given a hypothesized population mean. Use it to test whether a sample mean is consistent with a known or assumed population mean.", args: ARGS_Z_TEST, examples: EXAMPLES_Z_TEST },
    FnInfo { name: "ZTEST", category: 11, description: "Compatibility name for Z.TEST. Prefer Z.TEST in new formulas.", args: ARGS_ZTEST, examples: EXAMPLES_ZTEST },
];
