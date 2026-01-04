# ReAct Loop with LLM in Rust

这是一个用Rust实现的真正的ReAct（Reasoning and Acting）循环系统，集成了OpenAI GPT模型进行智能推理。

## 什么是ReAct？

ReAct是一个结合推理（Reasoning）和行动（Acting）的框架，让AI系统能够：
1. **思考**：使用大语言模型分析当前情况和目标
2. **行动**：基于推理选择并执行合适的工具
3. **观察**：获取行动的结果
4. **循环**：基于观察结果让LLM更新思考，继续下一轮

## 项目结构

- `src/main.rs` - 主要的ReAct循环实现，使用openai-api-rs库
- `Cargo.toml` - 项目依赖配置
- `.env.example` - 环境变量配置示例

## 核心特性

### 1. 真实的LLM集成
- 使用openai-api-rs库调用OpenAI GPT-4o或OpenRouter
- 支持OpenRouter（推荐）和OpenAI API
- 结构化的提示词工程
- 对话历史管理

### 2. 智能动作解析
- 正则表达式解析LLM输出
- 支持多种动作类型：Search、Calculate、Finish
- 错误处理和回退机制

### 3. 可扩展的工具系统
- 搜索工具：模拟信息检索
- 计算工具：支持四则运算
- 易于添加新工具

## 安装和运行

### 1. 设置API密钥

有三种方式设置API密钥：

**方式1: 使用.env文件（推荐）**
```bash
# 复制示例文件
cp .env.example .env

# 编辑.env文件，取消注释并填入你的API密钥
# OPENROUTER_API_KEY=sk-or-v1-your-actual-key-here
# 或者
# OPENAI_API_KEY=sk-your-actual-openai-key-here
```

**方式2: 环境变量**
```bash
# 使用OpenRouter (推荐)
export OPENROUTER_API_KEY=sk-or-v1-your-key-here

# 或者使用OpenAI API
export OPENAI_API_KEY=sk-your-openai-key-here
```

**方式3: 临时设置**
```bash
OPENROUTER_API_KEY=sk-or-v1-your-key-here cargo run --bin main
```

### 2. 运行程序
```bash
# 运行完整的ReAct循环
cargo run --bin main
```

## API支持

### OpenRouter (推荐)
- 支持多种模型选择
- 更好的价格和可用性
- 设置 `OPENROUTER_API_KEY` 环境变量

### OpenAI
- 直接使用OpenAI API
- 设置 `OPENAI_API_KEY` 环境变量

程序会优先使用OpenRouter，如果没有设置则使用OpenAI。

## 工作流程

1. **初始化**：加载工具和API客户端
2. **用户提问**：接收用户问题
3. **LLM推理**：调用GPT模型分析问题
4. **动作解析**：从LLM响应中提取结构化动作
5. **工具执行**：执行对应的工具函数
6. **结果反馈**：将观察结果反馈给LLM
7. **循环继续**：直到LLM决定完成任务

## 示例对话流程

```
用户: "计算 15 + 27"

迭代1:
AI思考: 用户要求计算15+27，我需要使用计算工具
行动: Calculate[15 + 27]
观察: 42

迭代2:
AI思考: 我已经得到了计算结果42，可以给出最终答案
行动: Finish[15 + 27 = 42]
```

## 扩展建议

1. **添加更多工具**：
   - 网络搜索API（Google、Bing）
   - 文件操作工具
   - 数据库查询工具
   - 天气API集成
   - 代码执行工具

2. **改进推理能力**：
   - 使用更强的模型（GPT-4）
   - 优化提示词工程
   - 添加思维链推理
   - 支持多轮对话记忆

3. **增强错误处理**：
   - API调用重试机制
   - 更好的动作解析容错
   - 工具执行异常处理
   - 网络错误恢复

4. **性能优化**：
   - 异步工具执行
   - 响应缓存机制
   - 并行处理多个工具
   - 流式响应处理

## 依赖说明

- `openai-api-rs`: OpenAI API的Rust客户端，支持OpenRouter
- `tokio`: 异步运行时
- `serde`: 序列化/反序列化JSON
- `regex`: 正则表达式解析LLM输出
- `anyhow`: 错误处理
- `dotenvy`: 加载.env文件中的环境变量