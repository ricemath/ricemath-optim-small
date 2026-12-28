import com.ricemath.optimsmall.kotlin.ErrorKind
import com.ricemath.optimsmall.kotlin.OptimSmallException
import com.ricemath.optimsmall.kotlin.brentMin
import com.ricemath.optimsmall.kotlin.choleskyFactor
import com.ricemath.optimsmall.kotlin.choleskySolve
import com.ricemath.optimsmall.kotlin.golden
import com.ricemath.optimsmall.kotlin.options
import com.ricemath.optimsmall.kotlin.optionsDefault
import com.ricemath.optimsmall.kotlin.version
import java.io.File
import kotlin.math.abs

/** The folder of the wrapper sources. */
private val MAIN_DIR = File("kotlin/src/main/kotlin/com/ricemath/optimsmall/kotlin")

/** The functions that the replay test replays. */
private val REPLAYED = setOf("golden", "brentMin", "choleskyFactor", "choleskySolve")

private fun fail(message: String): Nothing = throw IllegalStateException(message)

private fun check(ok: Boolean, message: String) {
    if (!ok) fail(message)
}

private fun camel(snake: String): String =
    snake.split("_").mapIndexed { i, w -> if (i == 0) w else w.replaceFirstChar { it.uppercase() } }
        .joinToString("")

private fun wrapperSource(): String =
    MAIN_DIR.listFiles { f -> f.extension == "kt" }!!.sortedBy { it.name }
        .joinToString("\n") { it.readText() }

private fun wrapperNames(): List<String> =
    Regex("^fun (\\w+)\\(", RegexOption.MULTILINE).findAll(wrapperSource())
        .map { it.groupValues[1] }.distinct().toList()

private fun headerNames(): List<String> {
    val header = File("capi/include/ricemath_optimsmall.h").readText()
    val pattern = Regex("^(?:int32_t|size_t|const char \\*) (rm_optimsmall_\\w+)\\(", RegexOption.MULTILINE)
    return pattern.findAll(header).map { it.groupValues[1] }.toList()
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "the header has no function: the pattern or the path is wrong")
    val source = wrapperSource()
    val reasons = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { line -> line.substringBefore("\t") to line.substringAfter("\t", "") }
    val missing = names.filter { name ->
        val base = camel(name.removePrefix("rm_optimsmall_").removeSuffix("_f32"))
        val called = source.contains("OptimSmall.$base(") || source.contains("OptimSmall.${base}F32(")
        !called && reasons[name].isNullOrBlank()
    }
    for (name in missing) {
        println("FAIL: $name has no Kotlin call and no reason in kotlin/not-in-this-package.tsv")
    }
    check(missing.isEmpty(), "functions with no wrapper: $missing")
    println("coverage ok: ${names.size} functions")
}

private fun problem(name: String, x: Double): Double = when (name) {
    "parabola" -> (x - 2) * (x - 2)
    "cosine" -> Math.cos(x)
    "exp_lin" -> Math.exp(x) - 2 * x
    "recip" -> x + 1 / x
    "offset" -> 1000 + (x - 0.3) * (x - 0.3)
    "far" -> (x - 1000.25) * (x - 1000.25)
    "edge" -> x
    else -> Double.NaN
}

private fun number(s: String): Double = if (s == "-") Double.NaN else s.toDouble()

private fun replayScalars(): Int {
    val eps = Math.ulp(1.0)
    var rows = 0
    for (line in File("tests/fixtures/cases.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val c = line.split("\t")
        val scalar = c[0] == "golden" || c[0] == "brent_min"
        if (!scalar || c[11] != "-" || problem(c[1], 0.5).isNaN()) continue
        val d = optionsDefault()
        val xtol = number(c[6])
        val ftol = number(c[7])
        val evals = number(c[8])
        val o = options(
            xtolAbs = if (xtol.isNaN()) d.xtolAbs else xtol,
            xtolRel = if (xtol.isNaN()) d.xtolRel else xtol,
            ftolAbs = if (ftol.isNaN()) d.ftolAbs else ftol,
            ftolRel = if (ftol.isNaN()) d.ftolRel else ftol,
            maxEvals = if (evals.isNaN()) d.maxEvals else evals.toInt(),
        )
        val name = c[1]
        val f: (Double) -> Double = { x -> problem(name, x) }
        val s = if (c[0] == "golden") {
            golden(f, number(c[3]), number(c[4]), o)
        } else {
            brentMin(f = f, a = number(c[3]), b = number(c[4]), options = o)
        }
        val got = if (c[10].toInt() == 0) s.x else s.value
        val want = number(c[12])
        val bound = number(c[15]) * number(c[16]) * (if (c[14] == "abs") 1.0 else eps)
        check(abs(got - want) <= bound, "$line got $got want $want bound $bound")
        rows++
    }
    return rows
}

private fun replay() {
    val rows = replayScalars()
    check(rows > 20, "too few rows replayed: $rows")
    // The factor of [4 2; 2 3] has 2 in its first entry (double).
    val a = doubleArrayOf(4.0, 2.0, 2.0, 3.0)
    choleskyFactor(a, 2)
    check(abs(a[0] - 2) < 1e-12 && abs(a[2] - 1) < 1e-12, "cholesky factor")
    val b = doubleArrayOf(8.0, 7.0)
    choleskySolve(a, 2, b)
    check(abs(4 * b[0] + 2 * b[1] - 8) < 1e-9 && abs(2 * b[0] + 3 * b[1] - 7) < 1e-9, "cholesky solve")
    // The same check in float.
    val af = floatArrayOf(4f, 2f, 2f, 3f)
    choleskyFactor(af, 2)
    check(abs(af[0] - 2) < 1e-5f && abs(af[2] - 1) < 1e-5f, "cholesky factor float")
    val bf = floatArrayOf(8f, 7f)
    choleskySolve(af, 2, bf)
    check(abs(4 * bf[0] + 2 * bf[1] - 8) < 1e-3f && abs(2 * bf[0] + 3 * bf[1] - 7) < 1e-3f, "cholesky solve float")
    println("float: tests/fixtures/cases.tsv holds f64 rows only, so the scalar rows run in double")
    for (name in wrapperNames().filter { it !in REPLAYED }) {
        println("no replay data: $name (the Java replay has no row of this function)")
    }
    println("replay ok: $rows rows")
}

private fun errors() {
    try {
        choleskyFactor(doubleArrayOf(1.0, 2.0, 2.0, 1.0), 2)
        fail("no exception for a matrix that is not positive definite")
    } catch (e: OptimSmallException) {
        check(e.kind() == ErrorKind.NOT_POSITIVE_DEFINITE, "kind ${e.kind()}")
    }
    try {
        choleskyFactor(a = DoubleArray(3), n = 2)
        fail("no exception for a bad length")
    } catch (e: OptimSmallException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field().isNotEmpty() && e.reason().isNotEmpty(), "field and reason are set")
    }
    val thrower: (Double) -> Double = { throw IllegalStateException("from the callback") }
    try {
        golden(thrower, 0.0, 5.0)
        fail("the callback exception did not come back")
    } catch (e: IllegalStateException) {
        check(e.message == "from the callback", "callback message")
    }
    check(version().isNotEmpty(), "version")
    println("errors ok")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    check(text.contains("## Release notes"), "no release notes")
    val names = wrapperNames()
    check(names.isNotEmpty(), "no wrapper function found")
    for (name in names) {
        check(text.contains("| `$name` |"), "the table of the page has no line for $name")
        check(text.contains("### $name\n"), "the page has no section for $name")
    }
    val line = text.lines().firstOrNull { it.startsWith("Not in this language:") } ?: ""
    for (row in File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }) {
        val name = row.substringBefore("\t").removePrefix("rm_optimsmall_").removeSuffix("_f32")
        check(line.contains(name), "the page does not name $name in its Not in this language line")
    }
    println("page ok: ${names.size} functions")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("usage: TestMain coverage|replay|errors|page")
    }
}
