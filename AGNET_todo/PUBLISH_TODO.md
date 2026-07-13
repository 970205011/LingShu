# Lingshu crates.io 发布待办

## ✅ 已发布

- [x] lingshu-types v0.10.0
- [x] lingshu-security v0.10.0
- [x] lingshu-state v0.10.0
- [x] lingshu-cron v0.10.0
- [x] lingshu-command-catalog v0.10.0
- [x] lingshu-embedding v0.10.0
- [x] lingshu-tools v0.10.0
- [x] lingshu-plugins v0.10.0
- [x] lingshu-lsp v0.10.0
- [x] lingshu-core v0.10.0
- [x] lingshu-gateway v0.10.0
- [x] lingshu-proxy v0.10.0
- [x] lingshu-acp v0.10.0
- [x] lingshu-sdk-core v0.10.0
- [x] lingshu-sdk-macros v0.10.0
- [x] lingshu-sdk v0.10.0
- [x] lingshu-cli v0.10.0

## 🎉 全部发布完成！

## 🚀 发布命令

```bash
# 先临时禁用清华镜像
sed -i 's/replace-with = '\''ustc'\''/# replace-with = '\''ustc'\''/' ~/.cargo/config.toml

# 按顺序发布（每步间隔至少30秒）
cargo publish -p lingshu-embedding --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-tools --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-plugins --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-lsp --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-core --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-gateway --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-proxy --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-acp --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-sdk-core --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-sdk-macros --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-sdk --registry crates-io --no-verify --allow-dirty
sleep 30
cargo publish -p lingshu-cli --registry crates-io --no-verify --allow-dirty

# 恢复清华镜像
sed -i 's/# replace-with = '\''ustc'\''/replace-with = '\''ustc'\''/' ~/.cargo/config.toml
```

## 📝 注意事项

1. **发布前**：确保邮箱已验证（已完成）
2. **发布顺序**：必须按依赖顺序发布，被依赖的包先发布
3. **间隔时间**：crates.io 索引需要时间同步，每步至少间隔 30 秒
4. **配置切换**：发布时需要临时禁用清华镜像，发布完成后恢复
5. **正式版本**：当前使用 `--no-verify --allow-dirty` 快速抢占，正式发布时去掉这些参数
