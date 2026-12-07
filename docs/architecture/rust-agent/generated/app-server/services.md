# App Server 进程组合

由 `serve` 以产品配置（`--product-home`）真实装配生成，只含进程层，不含 Agent 实例。重新生成：`cargo run -p xtask -- graph`。

```mermaid
%% Generated from live rutis diagnostics; do not edit.
flowchart LR
  subgraph process["process"]
    p1["root"]
    p2["rutis-loader"]
    p74["Attachments"]
    p73["goal"]
    p72["Questions"]
    p71["PromptSuggestion"]
    p70["PrepareModelHost"]
    p69["ContextCompaction"]
    p68["CommandRules"]
    p67["PromptSources"]
    p66["ShellInput"]
    p65["Recall"]
    p64["Wait"]
    p63["WorkspaceTools"]
    p62["BranchTool"]
    p61["ToolExecution"]
    p60["Permission"]
    p59["ModelProvider"]
    p58["Loop"]
    p57["Prompt"]
    p56["ContextPreparation"]
    p55["ToolRegistry"]
    p54["InputQueue"]
    p53["SessionMethods"]
    p52["TimelineTree"]
    p51["SessionBroadcast"]
    p50["session-title"]
    p49["PartRegistry"]
    p48["Transport"]
    p47["Rpc"]
    p46["Connection"]
    p45["UiHost"]
    p44["Collaboration"]
    p43["Agents"]
    p42["CollaborationDirectory"]
    p41["AgentDirectory"]
    p40["PluginManager"]
    p39["memory"]
    p38["CollaborationModelPolicy"]
    p37["HooksSettings"]
    p36["PermissionRules"]
    p35["SkillsCatalog"]
    p34["ExecutionBackend"]
    p33["Scratch"]
    p32["GitWorkspace"]
    p31["Terminals"]
    p30["ExecShellSettings"]
    p29["HostPlatform"]
    p28["PromptSuggestionSettings"]
    p27["ExecutionSettings"]
    p26["lsp"]
    p25["Mcp"]
    p24["McpPublication"]
    p23["AuxiliaryModelSettings"]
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
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p74
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p73
  p16 -->|"dim_app_server::settings::SettingsService"| p73
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p72
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p71
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p70
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p69
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p68
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p67
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p66
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p65
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p64
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p63
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p62
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p61
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p60
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p59
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p58
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p57
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p56
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p55
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p54
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p53
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p52
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p51
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p50
  p16 -->|"dim_app_server::settings::SettingsService"| p50
  p46 -->|"dim_app_server::connection::ConnectionHub"| p48
  p3 -->|"dim_app_server::control::ServerControl"| p48
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p48
  p43 -->|"dim_app_server::agents::AgentIndex"| p47
  p44 -->|"dim_app_server::collaboration::Collaboration"| p47
  p46 -->|"dim_app_server::connection::ConnectionHub"| p47
  p3 -->|"dim_app_server::control::ServerControl"| p47
  p8 -->|"dim_app_server::methods::ManagementMethods"| p47
  p2 -->|"rutis_loader::loader::Loader"| p47
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p46
  p3 -->|"dim_app_server::control::ServerControl"| p46
  p45 -->|"dim_app_server::ui_host::UiHost"| p46
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p44
  p43 -->|"dim_app_server::agents::AgentIndex"| p44
  p42 -->|"dim_app_server::collaboration::CollaborationDirectory"| p44
  p16 -->|"dim_app_server::settings::SettingsService"| p44
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p43
  p41 -->|"dim_app_server::agents::AgentDirectory"| p43
  p16 -->|"dim_app_server::settings::SettingsService"| p43
  p6 -->|"dim_app_server::storage::sqlite::SqliteStorage"| p43
  p7 -->|"dim_app_server::storage::timeline::SessionStore"| p43
  p2 -->|"rutis_loader::loader::Loader"| p43
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p40
  p8 -->|"dim_app_server::methods::ManagementMethods"| p40
  p2 -->|"rutis_loader::loader::Loader"| p40
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p39
  p8 -->|"dim_app_server::methods::ManagementMethods"| p39
  p16 -->|"dim_app_server::settings::SettingsService"| p39
  p8 -->|"dim_app_server::methods::ManagementMethods"| p38
  p16 -->|"dim_app_server::settings::SettingsService"| p38
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p37
  p8 -->|"dim_app_server::methods::ManagementMethods"| p37
  p16 -->|"dim_app_server::settings::SettingsService"| p37
  p8 -->|"dim_app_server::methods::ManagementMethods"| p36
  p16 -->|"dim_app_server::settings::SettingsService"| p36
  p29 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p35
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p35
  p8 -->|"dim_app_server::methods::ManagementMethods"| p35
  p16 -->|"dim_app_server::settings::SettingsService"| p35
  p29 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p34
  p8 -->|"dim_app_server::methods::ManagementMethods"| p34
  p8 -->|"dim_app_server::methods::ManagementMethods"| p33
  p8 -->|"dim_app_server::methods::ManagementMethods"| p32
  p16 -->|"dim_app_server::settings::SettingsService"| p32
  p29 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p31
  p8 -->|"dim_app_server::methods::ManagementMethods"| p31
  p29 -->|"dim_agent_capabilities::host_platform::HostPlatform"| p30
  p8 -->|"dim_app_server::methods::ManagementMethods"| p30
  p27 -->|"dim_agent_capabilities::execution_settings::ExecutionSettingsHost"| p29
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p29
  p16 -->|"dim_app_server::settings::SettingsService"| p28
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p27
  p16 -->|"dim_app_server::settings::SettingsService"| p27
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p26
  p16 -->|"dim_app_server::settings::SettingsService"| p26
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p25
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p25
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p25
  p24 -->|"dim_app_server::mcp::publication::Publication"| p25
  p8 -->|"dim_app_server::methods::ManagementMethods"| p25
  p16 -->|"dim_app_server::settings::SettingsService"| p25
  p1 -->|"dim_agent_capabilities::host::CredentialVariablesHost"| p24
  p16 -->|"dim_app_server::settings::SettingsService"| p24
  p16 -->|"dim_app_server::settings::SettingsService"| p23
  p4 -->|"dim_agent_capabilities::file_storage::FileStorage"| p22
  p16 -->|"dim_app_server::settings::SettingsService"| p22
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p21
  p8 -->|"dim_app_server::methods::ManagementMethods"| p21
  p16 -->|"dim_app_server::settings::SettingsService"| p21
  p41 -->|"dyn rutis_bridge::session::services::HostDispatch#sessions"| p21
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p20
  p8 -->|"dim_app_server::methods::ManagementMethods"| p20
  p16 -->|"dim_app_server::settings::SettingsService"| p20
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p19
  p49 -->|"dim_agent_runtime::parts::PartRegistry"| p18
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
  p43 -->|"dim_app_server::agents::AgentIndex"| p14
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
