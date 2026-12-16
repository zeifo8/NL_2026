using Printf

# функция, которую интегрируем
f(x) = x^2

# сумма площадей трапеций на заданном участке
function part_sum(a, h, first, last)
    total = 0.0

    for i in first:last
        x = a + i * h
        total += (f(x) + f(x + h)) * h / 2
    end

    return total
end

# последовательное вычисление
function sequential(a, b, n)
    h = (b - a) / n
    return part_sum(a, h, 0, n - 1)
end

# параллельное вычисление
function parallel(a, b, n)
    h = (b - a) / n
    workers = min(n, Threads.nthreads())
    parts = zeros(workers)

    Threads.@threads for k in 1:workers
        first = div((k - 1) * n, workers)
        last = div(k * n, workers) - 1

        parts[k] = part_sum(a, h, first, last)
    end

    return sum(parts)
end

# проверка правильности вычислений
function run_tests()
    @assert isapprox(sequential(0.0, 1.0, 2), 0.375)
    @assert isapprox(parallel(0.0, 1.0, 2), 0.375)
    println("Тест 1: вычисление двух трапеций — OK")

    a, b, n = -1.0, 2.0, 10000
    s = sequential(a, b, n)
    p = parallel(a, b, n)
    exact = (b^3 - a^3) / 3

    @assert isapprox(s, p; atol=1e-9)
    @assert abs(s - exact) < 1e-7
    @assert abs(p - exact) < 1e-7
    println("Тест 2: точность и совпадение результатов — OK")
end

function main()
    if ARGS == ["--test"]
        run_tests()
        return
    end

    length(ARGS) == 3 || error("Использование: julia main.jl <a> <b> <n>")

    a = parse(Float64, ARGS[1])
    b = parse(Float64, ARGS[2])
    n = parse(Int, ARGS[3])

    isfinite(a) && isfinite(b) || error("Границы должны быть конечными числами")
    n > 0 || error("Число разбиений должно быть положительным")

    exact = (b^3 - a^3) / 3

    # прогрев функций для корректного сравнения времени
    sequential(a, b, min(n, 1000))
    parallel(a, b, min(n, 1000))

    t1 = time_ns()
    s = sequential(a, b, n)
    seq_time = (time_ns() - t1) / 1e6

    t2 = time_ns()
    p = parallel(a, b, n)
    par_time = (time_ns() - t2) / 1e6

    println("Интервал: [$a, $b]")
    println("Разбиений: $n")
    println("Потоков Julia: $(Threads.nthreads())")

    @printf("Точное значение:   %.12f\n", exact)
    @printf("Последовательно:  %.12f\n", s)
    @printf("Параллельно:      %.12f\n", p)

    @printf("Погрешность последовательного: %.3e\n", abs(s - exact))
    @printf("Погрешность параллельного:      %.3e\n", abs(p - exact))

    @printf("Время последовательного: %.3f мс\n", seq_time)
    @printf("Время параллельного:      %.3f мс\n", par_time)

    println("Результаты совпадают: ", isapprox(s, p; atol=1e-9))
end

main()