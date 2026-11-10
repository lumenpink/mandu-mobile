package dev.dioxus.main

// A palavra 'in' no pacote 'in.twolp.mandu' é uma keyword reservada na gramática Kotlin.
// O escape com crases (`in`) é estritamente obrigatório pela especificação da linguagem
// para evitar erros de compilação em typealias e declarações de topo.
typealias BuildConfig = `in`.twolp.mandu.BuildConfig

class MainActivity : WryActivity()
