use std::time::Duration;

use alloy::{
    network::EthereumWallet, 
    primitives::{Address, U256, utils::parse_units}, 
    providers::{Provider, ProviderBuilder
    },
    signers::local::PrivateKeySigner, 
    sol
};
use eyre::Result;
use dotenvy::dotenv;

// ---------------------------------------------------------------------------
// ABI definition via sol! macro
//
// You can paste actual Solidity signatures here — no JSON needed.
// standard ERC-20.
// ---------------------------------------------------------------------------
sol!(
    #[allow(missing_docs)]
    #[sol(rpc)]  // generates a type-safe RPC client
    ERC20,
    r#"[
        {
            "type": "function",
            "name": "name",
            "inputs": [],
            "outputs": [{"type": "string"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "symbol",
            "inputs": [],
            "outputs": [{"type": "string"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "decimals",
            "inputs": [],
            "outputs": [{"type": "uint8"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "totalSupply",
            "inputs": [],
            "outputs": [{"type": "uint256"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "balanceOf",
            "inputs": [{"name": "account", "type": "address"}],
            "outputs": [{"type": "uint256"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "transfer",
            "inputs": [
                {"name": "to",     "type": "address"},
                {"name": "amount", "type": "uint256"}
            ],
            "outputs": [{"type": "bool"}],
            "stateMutability": "nonpayable"
        },
        {
            "type": "function",
            "name": "approve",
            "inputs": [
                {"name": "spender", "type": "address"},
                {"name": "amount",  "type": "uint256"}
            ],
            "outputs": [{"type": "bool"}],
            "stateMutability": "nonpayable"
        },
        {
            "type": "function",
            "name": "allowance",
            "inputs": [
                {"name": "owner",   "type": "address"},
                {"name": "spender", "type": "address"}
            ],
            "outputs": [{"type": "uint256"}],
            "stateMutability": "view"
        },
        {
            "type": "function",
            "name": "transferFrom",
            "inputs": [
                {"name": "from",   "type": "address"},
                {"name": "to",     "type": "address"},
                {"name": "amount", "type": "uint256"}
            ],
            "outputs": [{"type": "bool"}],
            "stateMutability": "nonpayable"
        },
        {
            "type": "event",
            "name": "Transfer",
            "inputs": [
                {"name": "from",  "type": "address", "indexed": true},
                {"name": "to",    "type": "address", "indexed": true},
                {"name": "value", "type": "uint256", "indexed": false}
            ],
            "anonymous": false
        },
        {
            "type": "event",
            "name": "Approval",
            "inputs": [
                {"name": "owner",   "type": "address", "indexed": true},
                {"name": "spender", "type": "address", "indexed": true},
                {"name": "value",   "type": "uint256", "indexed": false}
            ],
            "anonymous": false
        }
    ]"#
);

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    tracing::info!("Iniciando o exemplo de conexão com contrato inteligente usando Rust e Alloy");
    
    // Configuracao do ambiente
    let rpc_url = std::env::var("RPC_URL").expect("RPC_URL deve ser definido no .env ou como variável de ambiente");
    let chave_privada = std::env::var("PRIVATE_KEY").expect("PRIVATE_KEY deve ser definido no .env ou como variável de ambiente");
    let endereco_contrato: Address = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
        .to_owned()
        .parse()
        .expect("Endereço do contrato inválido"); // USDC na Ethereum Mainnet
    let endereco_destino: Address = "0x7dA2547202458D2540d64513D409A1c2bA57bA3A"
        .to_owned()
        .parse()
        .expect("Endereço de destino inválido"); // Exemplo de endereço de destino
    
    // Configuracao da carteira
    let signer: PrivateKeySigner = chave_privada.parse().expect("A chave privada precisa ser valida");
    let endereco_carteira = signer.address();
    let carteira = EthereumWallet::from(signer); // Chain ID 1 para Ethereum Mainnet

    // Configuracao do Provedor, que une conexao RPC e carteira
    let provedor = ProviderBuilder::new()
        .wallet(carteira.clone())
        .connect_http(rpc_url.parse().expect("RPC_URL precisa ser uma URL válida"));

    let chain_id = provedor.get_chain_id().await?;

    let usdc_contrato = ERC20::new(endereco_contrato, provedor.clone());

    tracing::info!("Sumario da configuração:");
    tracing::info!("Conectado à rede com Chain ID: {}", chain_id);
    tracing::info!("Endereço da carteira: {:?}", endereco_carteira);
    tracing::info!("Endereço do contrato USDC: {:?}", endereco_contrato);
    tracing::info!("Endereço de destino: {:?}", endereco_destino);

    let token_nome = usdc_contrato.name().call().await.expect("Falha ao obter o nome do token");
    let token_simbolo = usdc_contrato.symbol().call().await.expect("Falha ao obter o símbolo do token");
    let token_decimais = usdc_contrato.decimals().call().await.expect("Falha ao obter os decimais do token");
    let token_total_supply = usdc_contrato.totalSupply().call().await.expect("Falha ao obter o total supply do token");
    let saldo_carteira = usdc_contrato.balanceOf(endereco_carteira).call().await.expect("Falha ao obter o saldo da carteira");

    tracing::info!("Sumario do token:");
    tracing::info!("Nome do token: {}", token_nome);
    tracing::info!("Símbolo do token: {}", token_simbolo);
    tracing::info!("Decimais do token: {}", token_decimais);
    tracing::info!("Total supply do token: {}", token_total_supply);
    tracing::info!("Saldo da carteira: {}", saldo_carteira);

    let valor_transferencia: U256 = parse_units("0.1", token_decimais as u8)?.into();

    // Area de transferência de tokens
    // fill() popula nonce, gas, chainId etc. sem transmitir a transação
    let transacao_request = usdc_contrato.transfer(endereco_destino, valor_transferencia)
        .into_transaction_request();
    let detalhes_transacao_antes_envio = provedor.fill(transacao_request).await
        .expect("Falha ao obter os detalhes da transação antes do envio");
    if let Some(envelope) = detalhes_transacao_antes_envio.as_envelope() {
        tracing::info!("Hash da transação (antes do envio): {:?}", envelope.tx_hash());
    }
    tracing::info!("Detalhes da transação antes do envio: {:?}\n\n", detalhes_transacao_antes_envio);
    
    let executar_transacao_remota = false;

    if executar_transacao_remota {
        tracing::info!("Iniciando transferência de 0.1 unidade de USDC para {:?}...", endereco_destino);
        let recibo =usdc_contrato.transfer(endereco_destino, valor_transferencia)
            .send().await.expect("Falha ao enviar a transação de transferência")
            .with_required_confirmations(3)
            .with_timeout(Some(Duration::from_secs(120)))
            .get_receipt().await.expect("Falha ao obter o recibo da transação");
    
        tracing::info!("Transferência de 0.1 unidade de USDC para {:?} concluída com sucesso!\n\n", endereco_destino);
        tracing::info!("Detalhes da transacao: {:?}\n\n", recibo);
    }
    
    tracing::info!("Exemplo de conexão com contrato inteligente usando Rust e Alloy finalizado");
    Ok(())
}
