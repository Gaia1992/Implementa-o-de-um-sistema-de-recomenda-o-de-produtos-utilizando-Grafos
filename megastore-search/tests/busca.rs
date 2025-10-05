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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teste_busca_notebook() {
        let mut sistema = SistemaBusca::new();

        sistema.adicionar_produto(Produto {
            id: 1,
            nome: "Notebook Dell Inspiron".to_string(),
            categoria: "Eletrônicos".to_string(),
            marca: "Dell".to_string(),
        });

        let resultado = sistema.buscar_por_nome("notebook");
        assert_eq!(resultado.len(), 1);
        assert_eq!(resultado[0].marca, "Dell");
    }
}
