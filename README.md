# 🔧 BobKit

> **Bug bounty toolkit installer — built in Rust.**  
> Instala e gerencia as principais ferramentas de recon e pentest com um único comando.

```
╔═══════════════════════════════════════╗
║   BOB THE BUILDER TOOLS - RUST v3.0   ║
║          BY: NEVERL0G                 ║
╚═══════════════════════════════════════╝
```

---

## ✨ Features

- Menu interativo com cores no terminal
- Suporte a argumentos CLI (`--install`, `--list`, `--install-all`)
- Instalação por categoria ou individual
- Progresso visual com contagem `[1/17]`
- Escrito em Rust — rápido e sem dependências extras

---

## 📦 Ferramentas incluídas

### ProjectDiscovery
`nuclei` · `subfinder` · `httpx` · `naabu` · `interactsh` · `notify` · `tlsx` · `uncover` · `katana` · `dnsx` · `alterx` · `urlfinder` · `shuffledns` · `asnmap` · `cvemap` · `cdncheck` · `tldfinder` · e mais

### Tomnomnom
`waybackurls` · `assetfinder` · `httprobe` · `gf` · `gron` · `qsreplace` · `meg` · `ffuf` · `fff` · `unfurl` · `anew`

### Hakluke
`hakrawler` · `hakrevdns` · `haktldextract` · `haklistgen` · `hakcheckurl` · `haktrails` · e mais

### Adicionais
`dalfox` · `dirsearch` · `airixss` · `gau` · `gospider` · `gowitness` · `getJS` · `jaeles` · `kxss` · `metabigor` · `amass` · e mais

---

## 🚀 Instalação

### Pré-requisitos

- [Rust](https://rustup.rs/) instalado
- [Go](https://go.dev/dl/) instalado e no PATH

### Build

```bash
git clone https://github.com/0x13-ByteZer0/bobkit
cd bobkit
cargo build --release
```

O binário ficará em `target/release/bob_builder`.

Opcionalmente, mova para o PATH:

```bash
sudo mv target/release/bob_builder /usr/local/bin/
```

---

## 🖥️ Uso

### Modo interativo

```bash
bob_builder
```

### Modo CLI

```bash
# Instalar uma ferramenta específica
bob_builder --install nuclei

# Instalar tudo de uma vez
bob_builder --install-all

# Listar todas as ferramentas disponíveis
bob_builder --list

# Ajuda
bob_builder --help
```

---

## 📁 Estrutura do projeto

```
bobkit/
├── bob_builder.rs   # Código principal (Rust)
├── Cargo.toml       # Configuração do projeto
└── setup.sh         # Script bash legado (v2.0)
```

---

## ⚙️ Versões

| Versão | Linguagem | Notas |
|--------|-----------|-------|
| v2.0 | Bash | Script original com `lolcat` |
| v3.0 | Rust | Reescrito com CLI, cores ANSI e progresso |

---

## 📋 Requisitos do sistema

- Linux (Ubuntu/Debian recomendado)
- Go 1.21+
- Rust 1.70+

---

## 👤 Autor

**0x13-ByteZer0**  
Feito para a comunidade de bug bounty. Use com responsabilidade e apenas em ambientes autorizados.

---

## ⚠️ Aviso Legal

Este projeto é voltado exclusivamente para fins educacionais e para uso em programas de bug bounty legítimos. O autor não se responsabiliza pelo uso indevido das ferramentas instaladas.

---

## 📄 Licença

MIT License — sinta-se livre para usar, modificar e contribuir.
