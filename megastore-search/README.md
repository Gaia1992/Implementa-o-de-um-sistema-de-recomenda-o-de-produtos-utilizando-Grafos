# 🛍️ MegaStore Search System

## 📌 Descrição
Sistema de busca em Rust para a MegaStore, utilizando tabelas hash e grafos para consultas rápidas e recomendações.

## 🚀 Funcionalidades
- Indexação de produtos
- Busca por **nome**, **categoria** e **marca**
- Estrutura escalável para milhões de produtos

## 🧰 Tecnologias
- Rust
- hashbrown (tabelas hash)
- serde / serde_json (manipulação de dados)
- petgraph (grafos)

## ▶️ Como Executar
```bash
cargo run
```

## 🧪 Como Testar
```bash
cargo test
```

## 💰 Orçamento e Garantia
- Testes mensais de desempenho: **R$ 100,00/mês**
- Custo anual: **R$ 1.200,00**
- Garantia de 3 meses para manutenção corretiva.

## 📈 Resultados Esperados
- Tempo médio de busca: < 1 ms com 100 mil produtos.
- Sistema escalável e de baixo consumo de memória.
