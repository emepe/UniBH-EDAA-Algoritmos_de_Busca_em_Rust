# Algoritmos de Busca em Rust – UC Estrutura de Dados e Análise de Algoritmos | UniBH

Este repositório contém a implementação do experimento da aula **“Algoritmos de Busca em Rust – Experimento Prático (Aula 02)”** do professor Alexandre Montanha.[file:32]

## Objetivo do Experimento

Explorar, em Rust, o comportamento de dois algoritmos de busca sequencial em vetores e comparar seu desempenho em diferentes cenários.[file:32]

O experimento busca responder:
- Como o número de operações varia entre as duas abordagens.
- Como o tempo de execução muda com o tamanho do vetor.
- Em quais situações a interrupção antecipada traz ganho real.[file:32]

## Algoritmos Implementados

### 1. Busca Sequencial Simples

- Percorre **todo** o vetor, do início ao fim, verificando cada elemento.
- Mesmo após encontrar o alvo, continua iterando até o final.
- Retorna uma posição encontrada (se existir) e o total de operações.
- Custo: sempre \(n\) operações, onde \(n\) é o tamanho do vetor.[file:32]

### 2. Busca Sequencial com Interrupção Antecipada

- Percorre o vetor **até encontrar** o elemento procurado.
- Assim que encontra, interrompe a busca (usa `return` dentro do laço).
- Melhor caso: 1 operação (alvo na primeira posição).
- Pior caso: \(n\) operações (alvo no final ou inexistente).[file:32]

Ambas as versões medem:
- Número de operações.
- Tempo de execução com `std::time::Instant`.[file:32]

## Cenários Avaliados

O programa executa vários cenários, variando tamanho do vetor e posição do elemento alvo:[file:32]

1. **Elemento no início do vetor**  
   - Tamanhos: 1_000, 100_000, 1_000_000.  
   - Representa o melhor caso para a busca com interrupção.

2. **Elemento no meio do vetor**  
   - Mesmo tamanhos, alvo na posição intermediária.

3. **Elemento no final do vetor (pior caso)**  
   - Alvo na última posição.

4. **Elemento inexistente no vetor**  
   - Alvo não aparece no vetor, obrigando a busca percorrer tudo.

Em cada cenário o programa imprime:
- Resultado da busca.
- Número de operações realizadas.
- Tempo de execução para cada algoritmo.
- Uma análise comparativa indicando qual foi mais eficiente.[file:32]

## Como Executar

Pré-requisitos:
- Rust 1.70 ou superior.
- Editor de código (VS Code recomendado).
- Toolchain MSVC configurado no Windows.[file:32]

Comandos principais:

```bash
# Compilar e executar com otimizações
cargo run --release
