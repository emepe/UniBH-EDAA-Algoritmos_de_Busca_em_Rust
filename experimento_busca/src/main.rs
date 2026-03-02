use std::time::Instant;

/// Busca sequencial simples - sempre percorre todo o vetor
fn busca_sequencial_simples(vetor: &[i32], alvo: i32) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    let mut resultado = None;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            resultado = Some(i);
            // Continua procurando mesmo após encontrar
        }
    }

    (resultado, operacoes)
}

/// Busca sequencial com interrupção antecipada
fn busca_sequencial_interrompida(vetor: &[i32], alvo: i32) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            return (Some(i), operacoes);
        }
    }

    (None, operacoes)
}

/// Gera um vetor com valores de 1 até n
fn gerar_vetor(tamanho: usize) -> Vec<i32> {
    (1..=tamanho as i32).collect()
}

/// Executa experimento comparativo entre os dois algoritmos
fn executar_experimento(tamanho: usize, alvo: i32) {
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));
    println!("Tamanho do vetor: {}", tamanho);
    println!("Elemento procurado: {}", alvo);
    println!("{}", "=".repeat(60));

    // Busca Sequencial simples
    let inicio = Instant::now();
    let (resultado1, ops1) = busca_sequencial_simples(&vetor, alvo);
    let tempo1 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL SIMPLES:");
    println!("\tResultado: {:?}", resultado1);
    println!("\tOperações: {}", ops1);
    println!("\tTempo: {:?}", tempo1);

    // Busca Sequencial com interrupção
    let inicio = Instant::now();
    let (resultado2, ops2) = busca_sequencial_interrompida(&vetor, alvo);
    let tempo2 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL COM INTERRUPÇÃO:");
    println!("\tResultado: {:?}", resultado2);
    println!("\tOperações: {}", ops2);
    println!("\tTempo: {:?}", tempo2);

    // Análise Comparativa
    println!("\n📊 ANÁLISE COMPARATIVA:");
    println!(
        "\tDiferença de operações: {} operações",
        ops1.saturating_sub(ops2)
    );
    if tempo1 > tempo2 {
        println!("\tAlgoritmo com interrupção foi mais rápido");
    } else if tempo2 > tempo1 {
        println!("\tAlgoritmo simples foi mais rápido (provavelmente devido à variação)");
    } else {
        println!("\tTempos praticamente iguais");
    }
    println!("{}", "=".repeat(60));
}

// ========== FUNÇÕES DOS EXERCÍCIOS ==========

// Exercício 1: versão da busca para String
fn busca_sequencial_simples_str(vetor: &[String], alvo: &str) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    let mut resultado = None;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            resultado = Some(i);
        }
    }

    (resultado, operacoes)
}

// Exercício 1: gerar vetor de Strings "1", "2", "3", ...
fn gerar_vetor_strings(tamanho: usize) -> Vec<String> {
    (1..=tamanho as i32)
        .map(|n| n.to_string())
        .collect()
}

// Exercício 2: contar quantas vezes o elemento aparece
fn contar_ocorrencias(vetor: &[i32], alvo: i32) -> (usize, usize) {
    let mut operacoes = 0;
    let mut contagem = 0;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            contagem += 1;
        }
    }

    (contagem, operacoes)
}

// Exercício 3: imprimir linha de tabela para planilha
fn linha_tabela(tamanho: usize, posicao: &str, ops_simples: usize, ops_interr: usize) {
    let diff = ops_simples.saturating_sub(ops_interr);
    println!("{tamanho};{posicao};{ops_simples};{ops_interr};{diff}");
}

// Exercício 4: retorna todas as posições em que o elemento aparece
fn buscar_todas_posicoes(vetor: &[i32], alvo: i32) -> (Vec<usize>, usize) {
    let mut operacoes = 0;
    let mut posicoes = Vec::new();

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            posicoes.push(i);
        }
    }

    (posicoes, operacoes)
}

fn main() {
    println!("\n🔬 EXPERIMENTO: COMPARAÇÃO DE ALGORITMOS DE BUSCA\n");

    // Cenário 1: Elemento no início do vetor
    println!("\n🎯 CENÁRIO 1: Elemento no início (melhor caso para interrupção)");
    executar_experimento(1_000, 5);
    executar_experimento(100_000, 5);
    executar_experimento(1_000_000, 5);

    // Cenário 2: Elemento no meio do vetor
    println!("\n\n🎯 CENÁRIO 2: Elemento no meio do vetor");
    executar_experimento(1_000, 500);
    executar_experimento(100_000, 50_000);
    executar_experimento(1_000_000, 500_000);

    // Cenário 3: Elemento no final do vetor (pior caso)
    println!("\n\n🎯 CENÁRIO 3: Elemento no final (pior caso)");
    executar_experimento(1_000, 1_000);
    executar_experimento(100_000, 100_000);
    executar_experimento(1_000_000, 1_000_000);

    // Cenário 4: Elemento não existe
    println!("\n\n🎯 CENÁRIO 4: Elemento não existe no vetor");
    executar_experimento(1_000, -1);
    executar_experimento(100_000, -1);
    executar_experimento(1_000_000, -1);

    println!("\n\n✅ Experimento concluído!\n");

    // ===== Exercício 1: buscar Strings =====
    let vetor_str = gerar_vetor_strings(10);
    let (res_str, ops_str) = busca_sequencial_simples_str(&vetor_str, "5");
    println!(
        "\n[Exercício 1]\n   Busca por \"5\" em vetor de Strings: {:?}, operações: {}\n",
        res_str, ops_str
    );

    // ===== Exercício 2: contar ocorrências =====
    let vetor_ex2 = vec![1, 5, 3, 5, 5, 10];
    let (qtd, ops2) = contar_ocorrencias(&vetor_ex2, 5);
    println!(
        "[Exercício 2]\n   5 aparece {} vezes ({} operações).",
        qtd, ops2
    );

    // ===== Exercício 3: gerar linhas de tabela =====
    println!("\n[Exercício 3]\nTabela: \n(tamanho;posição;simples;interrompida;diferença)");
    linha_tabela(1_000, "início", 1_000, 5);
    linha_tabela(1_000, "meio", 1_000, 500);
    linha_tabela(1_000, "final", 1_000, 1_000);
    linha_tabela(100_000, "início", 100_000, 5);
    linha_tabela(100_000, "meio", 100_000, 50_000);
    linha_tabela(100_000, "final", 100_000, 100_000);
    linha_tabela(1_000_000, "início", 1_000_000, 5);
    linha_tabela(1_000_000, "meio", 1_000_000, 500_000);
    linha_tabela(1_000_000, "final", 1_000_000, 1_000_000);

    // ===== Exercício 4: todas as posições =====
    let vetor_ex4 = vec![1, 5, 3, 5, 5, 10];
    let (posicoes, ops4) = buscar_todas_posicoes(&vetor_ex4, 5);
    println!(
        "\n[Exercício 4]\n   5 encontrado nas posições {:?} ({} operações).\n",
        posicoes, ops4
    );
}
