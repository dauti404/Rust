use rand::RngExt; // biblioteca para gerar números aleatórios
use std::io; // importando a biblioteca de funções padrão do Rust
use std::cmp::Ordering; // função de comparação da lib padrão

fn main() {
	// Título do Jogo
	println!("Jogo da Advinhação");

	// variável com o número aleatório
	let number = rand::rng().random_range(1..101);

	// laço infinito
	loop{
		// Menu do usuário
		println!("Digite um número: ");
		let mut palpite = String::new();
		// variável onde é guardado o palpite
		io::stdin().read_line(&mut palpite).expect("Falha ao ler o palpite");

		// variável que converte a String em um interio de 32 bits sem sinal.
		let palpite: u32 = match palpite.trim().parse() {
			Ok(num) => num, // confirma o valor e continua
			Err(_) => continue, // avisa o erro e avança para a próxima iteração do loop
		};

		println!("Você digitou: {}", palpite);

		// compara o palpite do usuário para entrega do número aleatório
		match palpite.cmp(&number) {
			// dentro de um bloco usa-se ','
			Ordering::Less => println!("Muito Baixo"),
			Ordering::Greater => println!("Muito grande"),
			Ordering::Equal => {
				// dentro de um escopo, usa-se o ';'
				println!("Você acertou!");
				break;
			}
		}
	}
	println!("O número é: {}", number); // mostra o número aleatório para o usuário	
}