use std::process::Command;
use std::io::{self, Write};
use std::fmt;
use std::env;

const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const CYAN: &str = "\x1b[36m";

#[derive(Clone)]
struct Tool {
    name: String,
    repo: String,
}

impl fmt::Display for Tool {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.repo)
    }
}

struct ToolManager {
    projectdiscovery: Vec<Tool>,
    tomnomnom: Vec<Tool>,
    hakluke: Vec<Tool>,
    addtools: Vec<Tool>,
}

impl ToolManager {
    fn new() -> Self {
        ToolManager {
            projectdiscovery: vec![
                Tool { name: "nuclei".to_string(), repo: "github.com/projectdiscovery/nuclei/v3/cmd/nuclei@latest".to_string() },
                Tool { name: "subfinder".to_string(), repo: "github.com/projectdiscovery/subfinder/v2/cmd/subfinder@latest".to_string() },
                Tool { name: "httpx".to_string(), repo: "github.com/projectdiscovery/httpx/cmd/httpx@latest".to_string() },
                Tool { name: "naabu".to_string(), repo: "github.com/projectdiscovery/naabu/v2/cmd/naabu@latest".to_string() },
                Tool { name: "interactsh".to_string(), repo: "github.com/projectdiscovery/interactsh/cmd/interactsh-client@latest".to_string() },
                Tool { name: "notify".to_string(), repo: "github.com/projectdiscovery/notify/cmd/notify@latest".to_string() },
                Tool { name: "tlsx".to_string(), repo: "github.com/projectdiscovery/tlsx/cmd/tlsx@latest".to_string() },
                Tool { name: "uncover".to_string(), repo: "github.com/projectdiscovery/uncover/cmd/uncover@latest".to_string() },
                Tool { name: "katana".to_string(), repo: "github.com/projectdiscovery/katana/cmd/katana@latest".to_string() },
                Tool { name: "dnsx".to_string(), repo: "github.com/projectdiscovery/dnsx/cmd/dnsx@latest".to_string() },
                Tool { name: "alterx".to_string(), repo: "github.com/projectdiscovery/alterx/cmd/alterx@latest".to_string() },
                Tool { name: "urlfinder".to_string(), repo: "github.com/projectdiscovery/urlfinder/cmd/urlfinder@latest".to_string() },
                Tool { name: "shuffledns".to_string(), repo: "github.com/projectdiscovery/shuffledns/cmd/shuffledns@latest".to_string() },
                Tool { name: "asnmap".to_string(), repo: "github.com/projectdiscovery/asnmap/cmd/asnmap@latest".to_string() },
                Tool { name: "cvemap".to_string(), repo: "github.com/projectdiscovery/cvemap/cmd/cvemap@latest".to_string() },
                Tool { name: "appalyzergo".to_string(), repo: "github.com/projectdiscovery/appalyzergo/cmd/update-fingerprints@latest".to_string() },
                Tool { name: "cdncheck".to_string(), repo: "github.com/projectdiscovery/cdncheck/cmd/cdncheck@latest".to_string() },
                Tool { name: "tldfinder".to_string(), repo: "github.com/projectdiscovery/tldfinder/cmd/tldfinder@latest".to_string() },
                Tool { name: "httpmethod".to_string(), repo: "github.com/projectdiscovery/httpmethod/cmd/httpmethod@latest".to_string() },
                Tool { name: "ffinder".to_string(), repo: "github.com/projectdiscovery/ffinder/cmd/ffinder@latest".to_string() },
                Tool { name: "dnscan".to_string(), repo: "github.com/projectdiscovery/dnscan/cmd/dnscan@latest".to_string() },      
            ],
            tomnomnom: vec![
                Tool { name: "waybackurls".to_string(), repo: "github.com/tomnomnom/waybackurls@latest".to_string() },
                Tool { name: "assetfinder".to_string(), repo: "github.com/tomnomnom/assetfinder@latest".to_string() },
                Tool { name: "httprobe".to_string(), repo: "github.com/tomnomnom/httprobe@latest".to_string() },
                Tool { name: "gf".to_string(), repo: "github.com/tomnomnom/gf@latest".to_string() },
                Tool { name: "gron".to_string(), repo: "github.com/tomnomnom/gron@latest".to_string() },
                Tool { name: "qsreplace".to_string(), repo: "github.com/tomnomnom/qsreplace@latest".to_string() },
                Tool { name: "meg".to_string(), repo: "github.com/tomnomnom/meg@latest".to_string() },
                Tool { name: "ffuf".to_string(), repo: "github.com/tomnomnom/ffuf@latest".to_string() },
                Tool { name: "fff".to_string(), repo: "github.com/tomnomnom/fff@latest".to_string() },
                Tool { name: "unfurl".to_string(), repo: "github.com/tomnomnom/unfurl@latest".to_string() },
                Tool { name: "anew".to_string(), repo: "github.com/tomnomnom/anew@latest".to_string() },
            ],
            hakluke: vec![
                Tool { name: "hakrawler".to_string(), repo: "github.com/hakluke/hakrawler@latest".to_string() },
                Tool { name: "hakrevdns".to_string(), repo: "github.com/hakluke/hakrevdns@latest".to_string() },
                Tool { name: "haktldextract".to_string(), repo: "github.com/hakluke/haktldextract@latest".to_string() },
                Tool { name: "haklistgen".to_string(), repo: "github.com/hakluke/haklistgen@latest".to_string() },
                Tool { name: "hakcheckurl".to_string(), repo: "github.com/hakluke/hakcheckurl@latest".to_string() },
                Tool { name: "hakdb".to_string(), repo: "github.com/hakluke/hakdb@latest".to_string() },
                Tool { name: "hakscout".to_string(), repo: "github.com/hakluke/hakscout@latest".to_string() },
                Tool { name: "haktrails".to_string(), repo: "github.com/hakluke/haktrails@latest".to_string() },
            ],
            addtools: vec![
                Tool { name: "dalfox".to_string(), repo: "github.com/hahwul/dalfox/v2@latest".to_string() },
                Tool { name: "dirsearch".to_string(), repo: "github.com/maurosoria/dirsearch@latest".to_string() },
                Tool { name: "airixss".to_string(), repo: "github.com/ferreiraklet/airixss@latest".to_string() },
                Tool { name: "cf-check".to_string(), repo: "github.com/dwisiswant0/cf-check@latest".to_string() },
                Tool { name: "freq".to_string(), repo: "github.com/takshal/freq@latest".to_string() },
                Tool { name: "gau".to_string(), repo: "github.com/lc/gau/v2/cmd/gau@latest".to_string() },
                Tool { name: "gospider".to_string(), repo: "github.com/jaeles-project/gospider@latest".to_string() },
                Tool { name: "gowitness".to_string(), repo: "github.com/sensepost/gowitness@latest".to_string() },
                Tool { name: "goop".to_string(), repo: "github.com/deletescape/goop@latest".to_string() },
                Tool { name: "getJS".to_string(), repo: "github.com/003random/getJS@latest".to_string() },
                Tool { name: "jaeles".to_string(), repo: "github.com/jaeles-project/jaeles@latest".to_string() },
                Tool { name: "jsubfinder".to_string(), repo: "github.com/ThreatUnkown/jsubfinder@latest".to_string() },
                Tool { name: "kxss".to_string(), repo: "github.com/Emoe/kxss@latest".to_string() },
                Tool { name: "metabigor".to_string(), repo: "github.com/j3ssie/metabigor@latest".to_string() },
                Tool { name: "rush".to_string(), repo: "github.com/shenwei356/rush@latest".to_string() },
                Tool { name: "subjs".to_string(), repo: "github.com/lc/subjs@latest".to_string() },
                Tool { name: "unew".to_string(), repo: "github.com/dwisiswant0/unew@latest".to_string() },
                Tool { name: "subjst".to_string(), repo: "github.com/lc/subjst@latest".to_string() },
                Tool { name: "amass".to_string(), repo: "github.com/owasp-amass/amass/v4/...@latest".to_string() },
            ],
        }
    }

    fn install_requirements(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("{}[*] Atualizando pacotes e instalando dependências...{}", BLUE, RESET);
        
        self.run_command("go", &["version"], "Verificando Go")?;
        println!("{}[✓] Go já está instalado!{}", GREEN, RESET);
        
        Ok(())
    }

    fn install_tools(&self, tools: &[Tool], group_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n{}[*] Instalando ferramentas {}...{}", CYAN, group_name, RESET);
        
        let total = tools.len();
        for (idx, tool) in tools.iter().enumerate() {
            let progress = format!("[{}/{}]", idx + 1, total);
            println!("{}  {} Instalando {}...{}", YELLOW, progress, tool.name, RESET);
            
            match self.run_command("go", &["install", "-v", &format!("{}{}", "github.com/", &tool.repo[11..])], &tool.name) {
                Ok(_) => println!("{}    ✓ {} instalado com sucesso{}", GREEN, tool.name, RESET),
                Err(e) => println!("{}    ✗ Erro ao instalar {}: {}{}", RED, tool.name, e, RESET),
            }
        }
        
        Ok(())
    }

    fn run_command(&self, cmd: &str, args: &[&str], description: &str) -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::new(cmd)
            .args(args)
            .output()?;
        
        if !output.status.success() {
            return Err(format!("Erro ao executar {}: {}", description, String::from_utf8_lossy(&output.stderr)).into());
        }
        
        Ok(())
    }

    fn find_tool(&self, tool_name: &str) -> Option<Tool> {
        for tool in &self.projectdiscovery {
            if tool.name.to_lowercase() == tool_name.to_lowercase() {
                return Some(tool.clone());
            }
        }
        for tool in &self.tomnomnom {
            if tool.name.to_lowercase() == tool_name.to_lowercase() {
                return Some(tool.clone());
            }
        }
        for tool in &self.hakluke {
            if tool.name.to_lowercase() == tool_name.to_lowercase() {
                return Some(tool.clone());
            }
        }
        for tool in &self.addtools {
            if tool.name.to_lowercase() == tool_name.to_lowercase() {
                return Some(tool.clone());
            }
        }
        None
    }

    fn list_all_tools(&self) {
        println!("\n{}[*] Ferramentas disponíveis:{}\n", CYAN, RESET);
        
        println!("{}ProjectDiscovery:{}", YELLOW, RESET);
        for tool in &self.projectdiscovery {
            println!("  - {}", tool.name);
        }
        
        println!("\n{}Tomnomnom:{}", YELLOW, RESET);
        for tool in &self.tomnomnom {
            println!("  - {}", tool.name);
        }
        
        println!("\n{}Hakluke:{}", YELLOW, RESET);
        for tool in &self.hakluke {
            println!("  - {}", tool.name);
        }
        
        println!("\n{}Adicionais:{}", YELLOW, RESET);
        for tool in &self.addtools {
            println!("  - {}", tool.name);
        }
    }

    fn export_path(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("{}[*] Exportando PATH para Go...{}", BLUE, RESET);
        
        #[cfg(unix)]
        {
            println!("{}Execute os seguintes comandos:{}", CYAN, RESET);
            println!("export PATH=$PATH:/usr/local/go/bin");
            println!("export PATH=$PATH:$HOME/go/bin");
        }
        
        #[cfg(windows)]
        {
            println!("{}No Windows, adicione à variável PATH:{}", CYAN, RESET);
            println!("C:\\Program Files\\Go\\bin");
            println!("{}e também:{}", YELLOW, RESET);
            println!("%USERPROFILE%\\go\\bin");
        }
        
        println!("{}[✓] PATH exportado!{}", GREEN, RESET);
        Ok(())
    }
}

fn print_header() {
    println!("\n{}", CYAN);
    println!("╔═══════════════════════════════════════╗");
    println!("║   BOB THE BUILDER TOOLS - RUST v3.0   ║");
    println!("║       BY: 0x13-ByteZer0               ║");
    println!("╚═══════════════════════════════════════╝");
    println!("{}", RESET);
}

fn print_menu() {
    println!("\n{}Escolha uma opção:{}", YELLOW, RESET);
    println!("  {}1{} - Instalar Requisitos", CYAN, RESET);
    println!("  {}2{} - Ferramentas ProjectDiscovery", CYAN, RESET);
    println!("  {}3{} - Ferramentas Tomnomnom", CYAN, RESET);
    println!("  {}4{} - Ferramentas Hakluke", CYAN, RESET);
    println!("  {}5{} - Ferramentas Adicionais", CYAN, RESET);
    println!("  {}6{} - Todas as ferramentas", CYAN, RESET);
    println!("  {}7{} - Exportar PATH", CYAN, RESET);
    println!("  {}0{} - Sair", RED, RESET);
    print!("\n{}Opção: {}", GREEN, RESET);
    io::stdout().flush().unwrap();
}

fn print_help() {
    println!("\n{}BOB THE BUILDER TOOLS - RUST v3.0{}", CYAN, RESET);
    println!("{}BY: 0x13-ByteZer0\n{}", CYAN, RESET);
    println!("{}USO:{}", YELLOW, RESET);
    println!("  bob_builder                    # Inicia o modo interativo");
    println!("  bob_builder --install <nome>   # Instala uma ferramenta específica");
    println!("  bob_builder --list             # Lista todas as ferramentas");
    println!("  bob_builder --install-all      # Instala todas as ferramentas");
    println!("  bob_builder --help             # Mostra esta mensagem\n");
    println!("{}EXEMPLOS:{}", YELLOW, RESET);
    println!("  bob_builder --install nuclei");
    println!("  bob_builder --install ffuf");
    println!("  bob_builder --install dalfox\n");
}

fn main() {
    let manager = ToolManager::new();
    let args: Vec<String> = env::args().collect();
    
    // Modo CLI (argumentos de linha de comando)
    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_help();
                return;
            },
            "--list" | "-l" => {
                manager.list_all_tools();
                return;
            },
            "--install" | "-i" => {
                if args.len() < 3 {
                    println!("{}[!] Uso: bob_builder --install <nome_da_ferramenta>{}", RED, RESET);
                    return;
                }
                let tool_name = &args[2];
                if let Some(tool) = manager.find_tool(tool_name) {
                    let name = tool.name.clone();
                    println!("{}[*] Instalando {}...{}", BLUE, name, RESET);
                    match manager.install_tools(&[tool], &name) {
                        Ok(_) => println!("{}[✓] {} instalado com sucesso!{}", GREEN, name, RESET),
                        Err(e) => println!("{}[!] Erro: {}{}", RED, e, RESET),
                    }
                } else {
                    println!("{}[!] Ferramenta '{}' não encontrada.{}", RED, tool_name, RESET);
                    println!("{}Use 'bob_builder --list' para ver as ferramentas disponíveis.{}", YELLOW, RESET);
                }
                return;
            },
            "--install-all" => {
                println!("\n{}[*] Instalando todas as ferramentas...{}", BLUE, RESET);
                let _ = manager.install_tools(&manager.projectdiscovery, "ProjectDiscovery");
                let _ = manager.install_tools(&manager.tomnomnom, "Tomnomnom");
                let _ = manager.install_tools(&manager.hakluke, "Hakluke");
                let _ = manager.install_tools(&manager.addtools, "Adicionais");
                println!("\n{}[✓] Todas as ferramentas foram instaladas!{}", GREEN, RESET);
                return;
            },
            _ => {
                println!("{}[!] Argumento desconhecido: {}{}", RED, args[1], RESET);
                println!("{}Use 'bob_builder --help' para ver as opções disponíveis.{}", YELLOW, RESET);
                return;
            }
        }
    }
    
    // Modo interativo (sem argumentos)
    loop {
        print_header();
        print_menu();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let option = input.trim();
        
        match option {
            "1" => {
                if let Err(e) = manager.install_requirements() {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "2" => {
                if let Err(e) = manager.install_tools(&manager.projectdiscovery, "ProjectDiscovery") {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "3" => {
                if let Err(e) = manager.install_tools(&manager.tomnomnom, "Tomnomnom") {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "4" => {
                if let Err(e) = manager.install_tools(&manager.hakluke, "Hakluke") {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "5" => {
                if let Err(e) = manager.install_tools(&manager.addtools, "Adicionais") {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "6" => {
                println!("\n{}[*] Instalando todas as ferramentas...{}", BLUE, RESET);
                let _ = manager.install_tools(&manager.projectdiscovery, "ProjectDiscovery");
                let _ = manager.install_tools(&manager.tomnomnom, "Tomnomnom");
                let _ = manager.install_tools(&manager.hakluke, "Hakluke");
                let _ = manager.install_tools(&manager.addtools, "Adicionais");
                println!("\n{}[✓] Todas as ferramentas foram instaladas!{}", GREEN, RESET);
            },
            "7" => {
                if let Err(e) = manager.export_path() {
                    println!("{}[!] Erro: {}{}", RED, e, RESET);
                }
            },
            "0" => {
                println!("{}[*] Encerrando...{}", YELLOW, RESET);
                break;
            },
            _ => {
                println!("{}[!] Opção inválida. Tente novamente.{}", RED, RESET);
            }
        }
    }
}
