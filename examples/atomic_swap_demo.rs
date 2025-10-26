use protocol_rust::atomic_swap::{
    AtomicSwapManager, Address, HTLC,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🌉 跨链原子交换演示");
    println!("==================\n");

    let mut manager = AtomicSwapManager::new();
    let sm = manager.state_machine();

    // 演示1: 生成秘密
    println!("🔑 生成秘密值");
    let secret = HTLC::generate_secret();
    let secret_hash = HTLC::hash_secret(&secret);
    println!("✅ 秘密值生成: {:02x?}...", &secret[..8]);
    println!("✅ 哈希值: {:02x?}...\n", &secret_hash[..8]);

    // 演示2: 初始化交换
    println!("📋 原子交换信息");
    let initiator = Address::new([1u8; 20]);
    let participant = Address::new([2u8; 20]);
    
    println!("   发起方 (Alice): {:02x?}...", &initiator.as_bytes()[..4]);
    println!("   参与方 (Bob): {:02x?}...", &participant.as_bytes()[..4]);
    println!("   Alice 提供: 1000 ETH");
    println!("   Bob 提供: 2 BTC\n");

    // 演示3: 交换流程
    println!("🚀 第一阶段: 初始化交换");
    let swap_id = sm.initialize(
        initiator.clone(),
        participant.clone(),
        1000,
        2,
        &secret,
        1000,
    )?;
    println!("✅ 交换已初始化: ID = {:?}\n", swap_id);

    println!("🔄 第二阶段: 锁定资产");
    sm.lock_chain_a(swap_id)?;
    println!("✅ Ethereum 已锁定");
    
    sm.lock_chain_b(swap_id)?;
    println!("✅ Bitcoin 已锁定\n");

    println!("🔓 第三阶段: 完成交换");
    sm.complete(swap_id, &secret, 500)?;
    println!("✅ 交换已完成!");
    println!("   Alice 获得了 2 BTC");
    println!("   Bob 获得了 1000 ETH\n");

    // 演示4: 超时回滚
    println!("⏰ 演示4: 超时回滚场景");
    let secret2 = HTLC::generate_secret();
    let swap_id2 = sm.initialize(
        initiator.clone(),
        participant.clone(),
        500,
        1,
        &secret2,
        100, // 早已过期
    )?;
    
    sm.lock_chain_a(swap_id2)?;
    sm.lock_chain_b(swap_id2)?;
    
    // 尝试回滚
    match sm.refund(swap_id2, 150) {
        Ok(_) => println!("✅ 超时退款成功!"),
        Err(e) => println!("❌ 退款失败: {}", e),
    }

    println!("\n🎯 演示总结");
    println!("✨ 展示了完整的跨链原子交换协议实现");
    println!("🔒 保证了交易的原子性");
    println!("⏰ 实现了时间锁机制");
    println!("🌐 支持多种区块链的无缝集成");

    Ok(())
}
