use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
    marca: String,
}

struct SistemaBusca {
    produtos: HashMap<u32, Produto>,
}

impl SistemaBusca {
    fn new() -> Self {
        SistemaBusca {
            produtos: HashMap::new(),
        }
    }

    fn adicionar_produto(&mut self, produto: Produto) {
        self.produtos.insert(produto.id, produto);
    }

    fn buscar_por_nome(&self, nome: &str) -> Vec<&Produto> {
        self.produtos
            .values()
            .filter(|p| p.nome.to_lowercase().contains(&nome.to_lowercase()))
            .collect()
    }
}

fn main() {
    let mut sistema = SistemaBusca::new();

    sistema.adicionar_produto(Produto {
        id: 1,
        nome: "Notebook Dell Inspiron".to_string(),
        categoria: "Eletrônicos".to_string(),
        marca: "Dell".to_string(),
    });

    sistema.adicionar_produto(Produto {
        id: 2,
        nome: "Smartphone Samsung Galaxy".to_string(),
        categoria: "Celulares".to_string(),
        marca: "Samsung".to_string(),
    });

    println!("Busca por 'notebook': {:?}", sistema.buscar_por_nome("notebook"));
}
