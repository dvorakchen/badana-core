use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use wasmtime::{
    Config, Engine, InstanceAllocationStrategy, Linker, Module, PoolingAllocationConfig, Store,
};

pub(crate) struct PluginManager {
    engine: Engine,
    modules: Arc<RwLock<HashMap<String, Module>>>,
}

impl PluginManager {
    pub(crate) fn new() -> anyhow::Result<Self> {
        let mut config = Config::new();
        config.allocation_strategy(InstanceAllocationStrategy::Pooling(
            PoolingAllocationConfig::default(),
        ));
        let engine = Engine::new(&config)?;

        Ok(Self {
            engine,
            modules: Arc::default(),
        })
    }
}

impl PluginManager {
    pub(crate) fn load(&self, plugin_name: &str, file_path: &str) {
        // 读取新文件
        if let Ok(bytes) = std::fs::read(file_path)
            && let Ok(module) = Module::new(&self.engine, bytes)
        {
            // 获取写锁，更新注册表
            let mut modules = self.modules.write().unwrap();
            modules.insert(plugin_name.to_string(), module);
            println!("插件 {} 已热更新至最新版本！", plugin_name);
        }
    }

    // 每次处理 Web 请求时，临时实例化一个沙箱
    pub(crate) fn handle_request(&self, plugin_name: &str) -> anyhow::Result<()> {
        let modules = self.modules.read().unwrap();
        if let Some(module) = modules.get(plugin_name) {
            // 将 Module 提前处理成预实例 (InstancePre)
            let linker = Linker::new(&self.engine);
            // InstancePre 是高度优化的，调用它产生实例只需要不到 1 微秒！
            let instance_pre = linker.instantiate_pre(module)?;

            // --- Web 请求到来时 ---
            let mut store = Store::new(&self.engine, ());
            // 直接从池中极速拉起一个实例
            let instance = instance_pre.instantiate(&mut store)?;

            // 调用插件内部的 handle_request 逻辑...
            println!("正在路由给 {} 插件处理", plugin_name);
        } else {
            println!("插件未找到，返回 404");
        }

        Ok(())
    }
}
