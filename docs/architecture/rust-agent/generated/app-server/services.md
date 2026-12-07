# App Server 进程组合

由 `serve` 以产品配置（`--product-home`）真实装配生成，只含进程层，不含 Agent 实例。重新生成：`cargo run -p xtask -- graph`。

```mermaid
%% Generated from live rutis diagnostics; do not edit.
flowchart LR
  subgraph process["process"]
    p1["root"]
    p2["rutis-loader"]
    p73["Attachments"]
    p72["goal"]
    p71["Questions"]
    p70["PromptSuggestion"]
    p69["PrepareModelHost"]
    p68["ContextCompaction"]
    p67["CommandRules"]
    p66["PromptSources"]
    p65["ShellInput"]
    p64["Recall"]
    p63["Wait"]
    p62["WorkspaceTools"]
    p61["BranchTool"]
    p60["ToolExecution"]
    p59["Permission"]
    p58["ModelProvider"]
    p57["Loop"]
    p56["Prompt"]
    p55["ContextPreparation"]
    p54["ToolRegistry"]
    p53["InputQueue"]
    p52["SessionMethods"]
    p51["TimelineTree"]
    p50["SessionBroadcast"]
    p49["session-title"]
    p48["PartRegistry"]
    p47["Transport"]
    p46["Rpc"]
    p45["Connection"]
    p44["UiHost"]
    p43["Collaboration"]
    p42["Agents"]
    p41["CollaborationDirectory"]
    p40["AgentDirectory"]
    p39["PluginManager"]
    p38["memory"]
    p37["CollaborationModelPolicy"]
    p36["HooksSettings"]
    p35["PermissionRules"]
    p34["SkillsCatalog"]
    p33["ExecutionBackend"]
    p32["Scratch"]
    p31["GitWorkspace"]
    p30["Terminals"]
    p29["ExecShellSettings"]
    p28["HostPlatform"]
    p27["PromptSuggestionSettings"]
    p26["ExecutionSettings"]
    p25["lsp"]
    p24["Mcp"]
    p23["McpPublication"]
    p22["ModelLog"]
    p21["notifications"]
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
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p73
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p72
  p16 -->|"dim_app_server::settings::SettingsService"| p72
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p71
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p70
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p69
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p68
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p67
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p66
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p65
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p64
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p63
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p62
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p61
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p60
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p59
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p58
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p57
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p56
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p55
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p54
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p53
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p52
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p51
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p50
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p49
  p16 -->|"dim_app_server::settings::SettingsService"| p49
  p45 -->|"dim_app_server::connection::ConnectionHub"| p47
  p3 -->|"dim_app_server::control::ServerControl"| p47
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p47
  p42 -->|"dim_app_server::agents::AgentIndex"| p46
  p43 -->|"dim_app_server::collaboration::Collaboration"| p46
  p45 -->|"dim_app_server::connection::ConnectionHub"| p46
  p3 -->|"dim_app_server::control::ServerControl"| p46
  p8 -->|"dim_app_server::methods::ManagementMethods"| p46
  p2 -->|"rutis_loader::loader::Loader"| p46
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p45
  p3 -->|"dim_app_server::control::ServerControl"| p45
  p44 -->|"dim_app_server::ui_host::UiHost"| p45
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p43
  p42 -->|"dim_app_server::agents::AgentIndex"| p43
  p41 -->|"dim_app_server::collaboration::CollaborationDirectory"| p43
  p16 -->|"dim_app_server::settings::SettingsService"| p43
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p42
  p40 -->|"dim_app_server::agents::AgentDirectory"| p42
  p16 -->|"dim_app_server::settings::SettingsService"| p42
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p42
  p7 -->|"dim_app_server::storage::timeline::SessionStore"| p42
  p2 -->|"rutis_loader::loader::Loader"| p42
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p39
  p8 -->|"dim_app_server::methods::ManagementMethods"| p39
  p2 -->|"rutis_loader::loader::Loader"| p39
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p38
  p8 -->|"dim_app_server::methods::ManagementMethods"| p38
  p16 -->|"dim_app_server::settings::SettingsService"| p38
  p8 -->|"dim_app_server::methods::ManagementMethods"| p37
  p16 -->|"dim_app_server::settings::SettingsService"| p37
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p36
  p8 -->|"dim_app_server::methods::ManagementMethods"| p36
  p16 -->|"dim_app_server::settings::SettingsService"| p36
  p8 -->|"dim_app_server::methods::ManagementMethods"| p35
  p16 -->|"dim_app_server::settings::SettingsService"| p35
  p28 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p34
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p34
  p8 -->|"dim_app_server::methods::ManagementMethods"| p34
  p16 -->|"dim_app_server::settings::SettingsService"| p34
  p28 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p33
  p8 -->|"dim_app_server::methods::ManagementMethods"| p33
  p8 -->|"dim_app_server::methods::ManagementMethods"| p32
  p8 -->|"dim_app_server::methods::ManagementMethods"| p31
  p16 -->|"dim_app_server::settings::SettingsService"| p31
  p28 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p30
  p8 -->|"dim_app_server::methods::ManagementMethods"| p30
  p28 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p29
  p8 -->|"dim_app_server::methods::ManagementMethods"| p29
  p26 -->|"dim_agent_capabilities::execution_settings::ExecutionSettingsHost"| p28
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p28
  p16 -->|"dim_app_server::settings::SettingsService"| p27
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p26
  p16 -->|"dim_app_server::settings::SettingsService"| p26
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p25
  p16 -->|"dim_app_server::settings::SettingsService"| p25
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p24
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p24
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p24
  p23 -->|"dim_app_server::mcp::publication::Publication"| p24
  p8 -->|"dim_app_server::methods::ManagementMethods"| p24
  p16 -->|"dim_app_server::settings::SettingsService"| p24
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p23
  p16 -->|"dim_app_server::settings::SettingsService"| p23
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p22
  p16 -->|"dim_app_server::settings::SettingsService"| p22
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p21
  p8 -->|"dim_app_server::methods::ManagementMethods"| p21
  p16 -->|"dim_app_server::settings::SettingsService"| p21
  p40 -->|"dyn rutis_bridge::session::services::HostDispatch#sessions"| p21
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p20
  p8 -->|"dim_app_server::methods::ManagementMethods"| p20
  p16 -->|"dim_app_server::settings::SettingsService"| p20
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p19
  p48 -->|"dim_agent_runtime::parts::PartRegistry"| p18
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
  p42 -->|"dim_app_server::agents::AgentIndex"| p14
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
