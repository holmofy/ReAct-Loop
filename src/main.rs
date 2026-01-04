use anyhow::{anyhow, Result};
use dotenvy::dotenv;
use openai_api_rs::v1::api::OpenAIClient;
use openai_api_rs::v1::chat_completion::{self, chat_completion::ChatCompletionRequest};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    Search { query: String },
    Calculate { expression: String },
    Finish { answer: String },
}

#[derive(Debug, Clone)]
pub struct Observation {
    pub content: String,
    pub success: bool,
}

pub struct ReActAgent {
    pub tools: HashMap<String, Box<dyn Tool>>,
    pub max_iterations: usize,
    pub client: OpenAIClient,
}

pub trait Tool: Send + Sync {
    fn execute(&self, params: &str) -> Observation;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
}

// 简单的搜索工具
struct SearchTool;

impl Tool for SearchTool {
    fn execute(&self, query: &str) -> Observation {
        // 模拟搜索结果
        let results = match query {
            q if q.contains("天气") => "今天天气晴朗，温度25度",
            q if q.contains("时间") => "现在是2024年1月4日下午3点",
            q if q.contains("北京") => "北京是中国的首都，人口约2100万",
            q if q.contains("Python") => "Python是一种高级编程语言，广泛用于数据科学和Web开发",
            _ => "没有找到相关信息",
        };

        Observation {
            content: results.to_string(),
            success: true,
        }
    }

    fn name(&self) -> &str {
        "search"
    }

    fn description(&self) -> &str {
        "搜索相关信息，可以查询天气、时间、地理信息等"
    }
}

// 简单的计算工具
struct CalculatorTool;

impl Tool for CalculatorTool {
    fn execute(&self, expression: &str) -> Observation {
        // 简单的数学计算
        let expr = expression.trim();

        if let Some(captures) = Regex::new(r"(\d+(?:\.\d+)?)\s*\+\s*(\d+(?:\.\d+)?)")
            .unwrap()
            .captures(expr)
        {
            if let (Ok(a), Ok(b)) = (captures[1].parse::<f64>(), captures[2].parse::<f64>()) {
                return Observation {
                    content: (a + b).to_string(),
                    success: true,
                };
            }
        }

        if let Some(captures) = Regex::new(r"(\d+(?:\.\d+)?)\s*\*\s*(\d+(?:\.\d+)?)")
            .unwrap()
            .captures(expr)
        {
            if let (Ok(a), Ok(b)) = (captures[1].parse::<f64>(), captures[2].parse::<f64>()) {
                return Observation {
                    content: (a * b).to_string(),
                    success: true,
                };
            }
        }

        if let Some(captures) = Regex::new(r"(\d+(?:\.\d+)?)\s*-\s*(\d+(?:\.\d+)?)")
            .unwrap()
            .captures(expr)
        {
            if let (Ok(a), Ok(b)) = (captures[1].parse::<f64>(), captures[2].parse::<f64>()) {
                return Observation {
                    content: (a - b).to_string(),
                    success: true,
                };
            }
        }

        if let Some(captures) = Regex::new(r"(\d+(?:\.\d+)?)\s*/\s*(\d+(?:\.\d+)?)")
            .unwrap()
            .captures(expr)
        {
            if let (Ok(a), Ok(b)) = (captures[1].parse::<f64>(), captures[2].parse::<f64>()) {
                if b != 0.0 {
                    return Observation {
                        content: (a / b).to_string(),
                        success: true,
                    };
                }
            }
        }

        Observation {
            content: format!("无法计算表达式: {}", expr),
            success: false,
        }
    }

    fn name(&self) -> &str {
        "calculator"
    }

    fn description(&self) -> &str {
        "执行数学计算，支持加减乘除运算"
    }
}

impl ReActAgent {
    pub fn new(api_key: String, use_openrouter: bool) -> Result<Self> {
        let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();
        tools.insert("search".to_string(), Box::new(SearchTool));
        tools.insert("calculator".to_string(), Box::new(CalculatorTool));

        let client = if use_openrouter {
            OpenAIClient::builder()
                .with_endpoint("https://openrouter.ai/api/v1")
                .with_api_key(api_key)
                .build()
                .map_err(|e| anyhow!("创建OpenRouter客户端失败: {}", e))?
        } else {
            OpenAIClient::builder()
                .with_api_key(api_key)
                .build()
                .map_err(|e| anyhow!("创建OpenAI客户端失败: {}", e))?
        };

        Ok(Self {
            tools,
            max_iterations: 10,
            client,
        })
    }

    pub async fn run(&mut self, question: &str) -> Result<String> {
        println!("问题: {}", question);
        println!("开始ReAct循环...\n");

        let mut conversation_history = Vec::new();

        // 系统提示词
        let system_prompt = self.build_system_prompt();
        conversation_history.push(chat_completion::ChatCompletionMessage {
            role: chat_completion::MessageRole::system,
            content: chat_completion::Content::Text(system_prompt),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        });

        // 用户问题
        conversation_history.push(chat_completion::ChatCompletionMessage {
            role: chat_completion::MessageRole::user,
            content: chat_completion::Content::Text(question.to_string()),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        });

        for iteration in 1..=self.max_iterations {
            println!("=== 迭代 {} ===", iteration);

            // 调用大模型进行推理
            let response = self.call_llm(&conversation_history).await?;
            println!("AI思考: {}", response);

            // 解析AI的响应，提取动作
            let action = self.parse_action(&response)?;
            println!("解析动作: {:?}", action);

            // 检查是否完成
            if let Action::Finish { answer } = action {
                return Ok(answer);
            }

            // 执行动作并获取观察结果
            let observation = self.execute_action(&action);
            println!("观察结果: {:?}\n", observation);

            // 将AI响应和观察结果添加到对话历史
            conversation_history.push(chat_completion::ChatCompletionMessage {
                role: chat_completion::MessageRole::assistant,
                content: chat_completion::Content::Text(response),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            });

            conversation_history.push(chat_completion::ChatCompletionMessage {
                role: chat_completion::MessageRole::user,
                content: chat_completion::Content::Text(format!(
                    "观察结果: {}",
                    observation.content
                )),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            });
        }

        Ok("达到最大迭代次数，无法完成任务".to_string())
    }

    fn build_system_prompt(&self) -> String {
        let mut tools_desc = String::new();
        for (name, tool) in &self.tools {
            tools_desc.push_str(&format!("- {}: {}\n", name, tool.description()));
        }

        format!(
            r#"你是一个ReAct智能代理。你需要通过思考(Thought)和行动(Action)来回答用户问题。

可用工具:
{}

请按照以下格式回应:
思考: [你的推理过程]
行动: [选择的行动]

行动格式:
- Search[查询内容] - 搜索信息
- Calculate[数学表达式] - 计算数学表达式  
- Finish[最终答案] - 完成任务并给出答案

重要规则:
1. 每次回应都必须包含"思考:"和"行动:"
2. 当你获得足够信息回答问题时，使用Finish[答案]
3. 行动必须严格按照格式，用方括号包围参数
4. 思考要清晰说明你的推理过程"#,
            tools_desc
        )
    }

    async fn call_llm(
        &mut self,
        messages: &[chat_completion::ChatCompletionMessage],
    ) -> Result<String> {
        let req = ChatCompletionRequest::new(
            "deepseek/deepseek-r1-0528:free".to_string(),
            messages.to_vec(),
        );

        let result = self
            .client
            .chat_completion(req)
            .await
            .map_err(|e| anyhow!("API调用失败: {}", e))?;

        if let Some(choice) = result.choices.first() {
            match &choice.message.content {
                Some(text) => Ok(text.clone()),
                _ => Err(anyhow!("响应内容不是文本格式")),
            }
        } else {
            Err(anyhow!("未收到响应"))
        }
    }

    fn parse_action(&self, response: &str) -> Result<Action> {
        // 使用正则表达式解析动作
        if let Some(captures) = Regex::new(r"行动:\s*Search\[([^\]]+)\]")?.captures(response) {
            return Ok(Action::Search {
                query: captures[1].to_string(),
            });
        }

        if let Some(captures) = Regex::new(r"行动:\s*Calculate\[([^\]]+)\]")?.captures(response) {
            return Ok(Action::Calculate {
                expression: captures[1].to_string(),
            });
        }

        if let Some(captures) = Regex::new(r"行动:\s*Finish\[([^\]]+)\]")?.captures(response) {
            return Ok(Action::Finish {
                answer: captures[1].to_string(),
            });
        }

        // 如果没有找到明确的动作格式，尝试从内容推断
        if response.contains("搜索") || response.contains("查询") {
            eprintln!("未解析到Action，尝试根据内容推断Action: 搜索|查询");
            return Ok(Action::Search {
                query: "相关信息".to_string(),
            });
        }

        if response.contains("计算") {
            eprintln!("未解析到Action，尝试根据内容推断Action: 计算");
            return Ok(Action::Calculate {
                expression: "1+1".to_string(),
            });
        }

        Err(anyhow!("无法解析动作: {}", response))
    }

    fn execute_action(&self, action: &Action) -> Observation {
        match action {
            Action::Search { query } => {
                if let Some(tool) = self.tools.get("search") {
                    tool.execute(query)
                } else {
                    Observation {
                        content: "搜索工具不可用".to_string(),
                        success: false,
                    }
                }
            }
            Action::Calculate { expression } => {
                if let Some(tool) = self.tools.get("calculator") {
                    tool.execute(expression)
                } else {
                    Observation {
                        content: "计算工具不可用".to_string(),
                        success: false,
                    }
                }
            }
            Action::Finish { .. } => Observation {
                content: "任务完成".to_string(),
                success: true,
            },
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // 加载.env文件
    match dotenv() {
        Ok(_) => println!("已加载.env文件"),
        Err(_) => println!("未找到.env文件，使用系统环境变量"),
    }
    
    // 优先尝试OpenRouter，然后是OpenAI
    let (api_key, use_openrouter) = if let Ok(key) = env::var("OPENROUTER_API_KEY") {
        println!("使用OpenRouter API");
        (key, true)
    } else if let Ok(key) = env::var("OPENAI_API_KEY") {
        println!("使用OpenAI API");
        (key, false)
    } else {
        println!("错误: 未设置OPENROUTER_API_KEY或OPENAI_API_KEY环境变量");
        println!("请设置其中一个API密钥:");
        println!("  export OPENROUTER_API_KEY=sk-or-v1-your-key-here");
        println!("  或者");
        println!("  export OPENAI_API_KEY=sk-your-openai-key-here");
        println!("或者创建.env文件并添加对应的密钥");
        return Ok(());
    };

    let mut agent = ReActAgent::new(api_key, use_openrouter)?;

    // 测试不同类型的问题
    let questions = vec![
        "今天天气怎么样？",
        "计算 15 + 27",
        "北京有多少人口？",
        "计算 8 * 9 的结果",
    ];

    for question in questions {
        println!("{}", "=".repeat(60));
        match agent.run(question).await {
            Ok(answer) => println!("最终答案: {}\n", answer),
            Err(e) => println!("错误: {}\n", e),
        }
    }

    Ok(())
}
