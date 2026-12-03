# App Server 进程组合

由 `serve` 以产品配置（`--product-home`）真实装配生成，只含进程层，不含 Agent 实例。重新生成：`cargo run -p xtask -- graph`。

```mermaid
%% Generated from live rutis diagnostics; do not edit.
flowchart LR
  subgraph process["process"]
    p1["root"]
    p2["rutis-loader"]
    p70["Attachments"]
    p69["goal"]
    p68["Questions"]
    p67["PromptSuggestion"]
    p66["PrepareModelHost"]
    p65["ContextCompaction"]
    p64["CommandRules"]
    p63["PromptSources"]
    p62["ShellInput"]
    p61["Recall"]
    p60["Wait"]
    p59["WorkspaceTools"]
    p58["BranchTool"]
    p57["ToolExecution"]
    p56["Permission"]
    p55["ModelProvider"]
    p54["Loop"]
    p53["Prompt"]
    p52["ContextPreparation"]
    p51["ToolRegistry"]
    p50["InputQueue"]
    p49["SessionMethods"]
    p48["TimelineTree"]
    p47["SessionBroadcast"]
    p46["session-title"]
    p45["PartRegistry"]
    p44["Transport"]
    p43["Rpc"]
    p42["Connection"]
    p41["UiHost"]
    p40["Collaboration"]
    p39["Agents"]
    p38["CollaborationDirectory"]
    p37["AgentDirectory"]
    p36["PluginManager"]
    p35["CollaborationModelPolicy"]
    p34["HooksSettings"]
    p33["PermissionRules"]
    p32["SkillsCatalog"]
    p31["ExecutionBackend"]
    p30["Scratch"]
    p29["GitWorkspace"]
    p28["Terminals"]
    p27["ExecShellSettings"]
    p26["HostPlatform"]
    p25["PromptSuggestionSettings"]
    p24["ExecutionSettings"]
    p23["lsp"]
    p22["Mcp"]
    p21["McpPublication"]
    p20["ModelLog"]
    p19["browser"]
    p18["web"]
    p17["SettingsMethods"]
    p16["Settings"]
    p15["Modality"]
    p14["Provider"]
    p13["GrokOAuth"]
    p12["OpenAICodexOAuth"]
    p11["ManagedProviderMethods"]
    p10["PluginFiles"]
    p9["ManagedProviders"]
    p8["ManagementMethods"]
    p7["SessionStore"]
    p6["SqliteStorage"]
    p5["Aimux"]
    p4["FileStorage"]
    p3["ServerControl"]
  end
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p70
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p69
  p16 -->|"dim_app_server::settings::SettingsService"| p69
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p68
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p67
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p66
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p65
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p64
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p63
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p62
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p61
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p60
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p59
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p58
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p57
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p56
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p55
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p54
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p53
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p52
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p51
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p50
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p49
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p48
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p47
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p46
  p16 -->|"dim_app_server::settings::SettingsService"| p46
  p42 -->|"dim_app_server::connection::ConnectionHub"| p44
  p3 -->|"dim_app_server::control::ServerControl"| p44
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p44
  p39 -->|"dim_app_server::agents::AgentIndex"| p43
  p40 -->|"dim_app_server::collaboration::Collaboration"| p43
  p42 -->|"dim_app_server::connection::ConnectionHub"| p43
  p3 -->|"dim_app_server::control::ServerControl"| p43
  p8 -->|"dim_app_server::methods::ManagementMethods"| p43
  p2 -->|"rutis_loader::loader::Loader"| p43
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p42
  p3 -->|"dim_app_server::control::ServerControl"| p42
  p41 -->|"dim_app_server::ui_host::UiHost"| p42
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p40
  p39 -->|"dim_app_server::agents::AgentIndex"| p40
  p38 -->|"dim_app_server::collaboration::CollaborationDirectory"| p40
  p16 -->|"dim_app_server::settings::SettingsService"| p40
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p39
  p37 -->|"dim_app_server::agents::AgentDirectory"| p39
  p16 -->|"dim_app_server::settings::SettingsService"| p39
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p39
  p7 -->|"dim_app_server::storage::timeline::SessionStore"| p39
  p2 -->|"rutis_loader::loader::Loader"| p39
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p36
  p8 -->|"dim_app_server::methods::ManagementMethods"| p36
  p2 -->|"rutis_loader::loader::Loader"| p36
  p8 -->|"dim_app_server::methods::ManagementMethods"| p35
  p16 -->|"dim_app_server::settings::SettingsService"| p35
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p34
  p8 -->|"dim_app_server::methods::ManagementMethods"| p34
  p16 -->|"dim_app_server::settings::SettingsService"| p34
  p8 -->|"dim_app_server::methods::ManagementMethods"| p33
  p16 -->|"dim_app_server::settings::SettingsService"| p33
  p26 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p32
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p32
  p8 -->|"dim_app_server::methods::ManagementMethods"| p32
  p16 -->|"dim_app_server::settings::SettingsService"| p32
  p26 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p31
  p8 -->|"dim_app_server::methods::ManagementMethods"| p31
  p8 -->|"dim_app_server::methods::ManagementMethods"| p30
  p8 -->|"dim_app_server::methods::ManagementMethods"| p29
  p26 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p28
  p8 -->|"dim_app_server::methods::ManagementMethods"| p28
  p26 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p27
  p8 -->|"dim_app_server::methods::ManagementMethods"| p27
  p24 -->|"dim_agent_capabilities::execution_settings::ExecutionSettingsHost"| p26
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p26
  p16 -->|"dim_app_server::settings::SettingsService"| p25
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p24
  p16 -->|"dim_app_server::settings::SettingsService"| p24
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p23
  p16 -->|"dim_app_server::settings::SettingsService"| p23
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p22
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p22
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p22
  p21 -->|"dim_app_server::mcp::publication::Publication"| p22
  p8 -->|"dim_app_server::methods::ManagementMethods"| p22
  p16 -->|"dim_app_server::settings::SettingsService"| p22
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p21
  p16 -->|"dim_app_server::settings::SettingsService"| p21
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p20
  p16 -->|"dim_app_server::settings::SettingsService"| p20
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p19
  p45 -->|"dim_agent_runtime::parts::PartRegistry"| p18
  p16 -->|"dim_app_server::settings::SettingsService"| p18
  p8 -->|"dim_app_server::methods::ManagementMethods"| p17
  p16 -->|"dim_app_server::settings::SettingsService"| p17
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p16
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p16
  p14 -->|"dim_agent_capabilities::host::ModelSelectionHost"| p15
  p14 -->|"dim_agent_capabilities::host::SelectableModelsHost"| p15
  p8 -->|"dim_app_server::methods::ManagementMethods"| p15
  p16 -->|"dim_app_server::settings::SettingsService"| p15
  p5 -->|"dim_agent_capabilities::host::ModelHost"| p14
  p39 -->|"dim_app_server::agents::AgentIndex"| p14
  p12 -->|"dim_app_server::codex_oauth::OpenAICodexOAuthService"| p14
  p13 -->|"dim_app_server::grok_oauth::GrokOAuthService"| p14
  p9 -->|"dim_app_server::managed_provider::ManagedProviders"| p14
  p8 -->|"dim_app_server::methods::ManagementMethods"| p14
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p14
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p13
  p8 -->|"dim_app_server::methods::ManagementMethods"| p13
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p12
  p8 -->|"dim_app_server::methods::ManagementMethods"| p12
  p9 -->|"dim_app_server::managed_provider::ManagedProviders"| p11
  p8 -->|"dim_app_server::methods::ManagementMethods"| p11
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p10
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p7
```
