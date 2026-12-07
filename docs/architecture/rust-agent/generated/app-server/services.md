# App Server 进程组合

由 `serve` 以产品配置（`--product-home`）真实装配生成，只含进程层，不含 Agent 实例。重新生成：`cargo run -p xtask -- graph`。

```mermaid
%% Generated from live rutis diagnostics; do not edit.
flowchart LR
  subgraph process["process"]
    p1["root"]
    p2["rutis-loader"]
    p72["Attachments"]
    p71["goal"]
    p70["Questions"]
    p69["PromptSuggestion"]
    p68["PrepareModelHost"]
    p67["ContextCompaction"]
    p66["CommandRules"]
    p65["PromptSources"]
    p64["ShellInput"]
    p63["Recall"]
    p62["Wait"]
    p61["WorkspaceTools"]
    p60["BranchTool"]
    p59["ToolExecution"]
    p58["Permission"]
    p57["ModelProvider"]
    p56["Loop"]
    p55["Prompt"]
    p54["ContextPreparation"]
    p53["ToolRegistry"]
    p52["InputQueue"]
    p51["SessionMethods"]
    p50["TimelineTree"]
    p49["SessionBroadcast"]
    p48["session-title"]
    p47["PartRegistry"]
    p46["Transport"]
    p45["Rpc"]
    p44["Connection"]
    p43["UiHost"]
    p42["Collaboration"]
    p41["Agents"]
    p40["CollaborationDirectory"]
    p39["AgentDirectory"]
    p38["PluginManager"]
    p37["memory"]
    p36["CollaborationModelPolicy"]
    p35["HooksSettings"]
    p34["PermissionRules"]
    p33["SkillsCatalog"]
    p32["ExecutionBackend"]
    p31["Scratch"]
    p30["GitWorkspace"]
    p29["Terminals"]
    p28["ExecShellSettings"]
    p27["HostPlatform"]
    p26["PromptSuggestionSettings"]
    p25["ExecutionSettings"]
    p24["lsp"]
    p23["Mcp"]
    p22["McpPublication"]
    p21["ModelLog"]
    p20["computer"]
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
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p72
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p71
  p16 -->|"dim_app_server::settings::SettingsService"| p71
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p70
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p69
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p68
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p67
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p66
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p65
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p64
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p63
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p62
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p61
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p60
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p59
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p58
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p57
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p56
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p55
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p54
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p53
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p52
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p51
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p50
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p49
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p48
  p16 -->|"dim_app_server::settings::SettingsService"| p48
  p44 -->|"dim_app_server::connection::ConnectionHub"| p46
  p3 -->|"dim_app_server::control::ServerControl"| p46
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p46
  p41 -->|"dim_app_server::agents::AgentIndex"| p45
  p42 -->|"dim_app_server::collaboration::Collaboration"| p45
  p44 -->|"dim_app_server::connection::ConnectionHub"| p45
  p3 -->|"dim_app_server::control::ServerControl"| p45
  p8 -->|"dim_app_server::methods::ManagementMethods"| p45
  p2 -->|"rutis_loader::loader::Loader"| p45
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p44
  p3 -->|"dim_app_server::control::ServerControl"| p44
  p43 -->|"dim_app_server::ui_host::UiHost"| p44
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p42
  p41 -->|"dim_app_server::agents::AgentIndex"| p42
  p40 -->|"dim_app_server::collaboration::CollaborationDirectory"| p42
  p16 -->|"dim_app_server::settings::SettingsService"| p42
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p41
  p39 -->|"dim_app_server::agents::AgentDirectory"| p41
  p16 -->|"dim_app_server::settings::SettingsService"| p41
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p41
  p7 -->|"dim_app_server::storage::timeline::SessionStore"| p41
  p2 -->|"rutis_loader::loader::Loader"| p41
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p38
  p8 -->|"dim_app_server::methods::ManagementMethods"| p38
  p2 -->|"rutis_loader::loader::Loader"| p38
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p37
  p8 -->|"dim_app_server::methods::ManagementMethods"| p37
  p16 -->|"dim_app_server::settings::SettingsService"| p37
  p8 -->|"dim_app_server::methods::ManagementMethods"| p36
  p16 -->|"dim_app_server::settings::SettingsService"| p36
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p35
  p8 -->|"dim_app_server::methods::ManagementMethods"| p35
  p16 -->|"dim_app_server::settings::SettingsService"| p35
  p8 -->|"dim_app_server::methods::ManagementMethods"| p34
  p16 -->|"dim_app_server::settings::SettingsService"| p34
  p27 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p33
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p33
  p8 -->|"dim_app_server::methods::ManagementMethods"| p33
  p16 -->|"dim_app_server::settings::SettingsService"| p33
  p27 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p32
  p8 -->|"dim_app_server::methods::ManagementMethods"| p32
  p8 -->|"dim_app_server::methods::ManagementMethods"| p31
  p8 -->|"dim_app_server::methods::ManagementMethods"| p30
  p16 -->|"dim_app_server::settings::SettingsService"| p30
  p27 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p29
  p8 -->|"dim_app_server::methods::ManagementMethods"| p29
  p27 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p28
  p8 -->|"dim_app_server::methods::ManagementMethods"| p28
  p25 -->|"dim_agent_capabilities::execution_settings::ExecutionSettingsHost"| p27
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p27
  p16 -->|"dim_app_server::settings::SettingsService"| p26
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p25
  p16 -->|"dim_app_server::settings::SettingsService"| p25
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p24
  p16 -->|"dim_app_server::settings::SettingsService"| p24
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p23
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p23
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p23
  p22 -->|"dim_app_server::mcp::publication::Publication"| p23
  p8 -->|"dim_app_server::methods::ManagementMethods"| p23
  p16 -->|"dim_app_server::settings::SettingsService"| p23
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p22
  p16 -->|"dim_app_server::settings::SettingsService"| p22
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p21
  p16 -->|"dim_app_server::settings::SettingsService"| p21
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p20
  p8 -->|"dim_app_server::methods::ManagementMethods"| p20
  p16 -->|"dim_app_server::settings::SettingsService"| p20
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p19
  p47 -->|"dim_agent_runtime::parts::PartRegistry"| p18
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
  p41 -->|"dim_app_server::agents::AgentIndex"| p14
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
