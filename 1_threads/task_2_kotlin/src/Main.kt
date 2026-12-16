import java.io.File

data class Peak(val index: Int, val value: Double)

// проверка, является ли элемент пиком
fun isPeak(values: DoubleArray, i: Int): Boolean =
    values[i] > values[i - 1] && values[i] > values[i + 1]

// последовательный поиск
fun sequential(values: DoubleArray): List<Peak> =
    (1 until values.lastIndex)
        .filter { isPeak(values, it) }
        .map { Peak(it, values[it]) }

// параллельный поиск
fun parallel(values: DoubleArray, threadCount: Int): List<Peak> {
    val count = values.size - 2
    if (count <= 0) return emptyList()

    val workers = minOf(threadCount, count)
    val parts = Array(workers) { mutableListOf<Peak>() }

    val jobs = (0 until workers).map { w ->
        val from = 1 + w * count / workers
        val to = 1 + (w + 1) * count / workers

        Thread {
            for (i in from until to) {
                if (isPeak(values, i)) {
                    parts[w].add(Peak(i, values[i]))
                }
            }
        }.apply { start() }
    }

    jobs.forEach { it.join() }
    return parts.flatMap { it }
}

// два теста без дополнительных библиотек
fun runTests() {
    val values = doubleArrayOf(0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 4.0, 2.0, 6.0, 0.0)
    val expected = listOf(Peak(1, 3.0), Peak(3, 5.0), Peak(8, 6.0))

    check(sequential(values) == expected)
    println("Тест 1: последовательный поиск — OK")

    for (threads in 1..4) {
        check(parallel(values, threads) == expected)
    }
    check(parallel(doubleArrayOf(5.0, 4.0), 2).isEmpty())
    println("Тест 2: параллельный поиск и границы — OK")
}

fun main(args: Array<String>) {
    if (args.size == 1 && args[0] == "--test") {
        runTests()
        return
    }

    require(args.size == 2) {
        "Использование: <файл> <число потоков>"
    }

    val threadCount = args[1].toIntOrNull()
        ?: error("Некорректное число потоков")
    require(threadCount > 0) { "Число потоков должно быть положительным" }

    val text = File(args[0]).readText()
    require(text.isNotBlank()) { "Файл пуст" }

    val values = text.trim()
        .split(Regex("\\s+"))
        .map { it.toDouble() }
        .toDoubleArray()

    require(values.all { it.isFinite() }) {
        "Значения должны быть конечными числами"
    }

    val seq = sequential(values)
    val par = parallel(values, threadCount)

    println("Количество элементов: ${values.size}")
    println("Использовано потоков: ${minOf(threadCount, (values.size - 2).coerceAtLeast(0))}")
    println("Найдено пиков: ${par.size}")

    for (peak in par) {
        println("Индекс ${peak.index}: значение ${peak.value}")
    }

    println("Результаты совпадают: ${seq == par}")
}