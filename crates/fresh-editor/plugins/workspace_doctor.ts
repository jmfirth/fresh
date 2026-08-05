/// <reference path="./lib/fresh.d.ts" />

/**
 * Workspace Doctor
 *
 * A read-only, authority-aware explanation of the environment Fresh will use
 * for the active file. The host owns executable probing; this plugin owns only
 * presentation and remediation text.
 */

const editor = getEditor();

interface LspServerConfig {
  command?: string;
  enabled?: boolean;
  name?: string | null;
}

interface FormatterConfig {
  command?: string;
}

interface OnSaveConfig {
  command?: string;
  enabled?: boolean;
}

interface LanguageConfig {
  formatter?: FormatterConfig | null;
  format_on_save?: boolean;
  on_save?: OnSaveConfig[];
}

interface FreshConfig {
  lsp_enabled?: boolean;
  lsp?: Record<string, LspServerConfig | LspServerConfig[]>;
  universal_lsp?: Record<string, LspServerConfig | LspServerConfig[]>;
  languages?: Record<string, LanguageConfig>;
}

interface ToolProbe {
  section: "Language servers" | "Format and save tools";
  language: string;
  command: string;
  label: string;
  enabled: boolean;
  checked: boolean;
  exists: boolean;
  install?: string;
}

let doctorBufferId: number | null = null;
let sourceBufferId: number | null = null;
let refreshGeneration = 0;

const INSTALL_COMMANDS: Record<string, string> = {
  "rust-analyzer": "rustup component add rust-analyzer",
  "typescript-language-server":
    "npm install -g typescript-language-server typescript",
  pylsp: "pip install python-lsp-server",
  pyright: "npm install -g pyright",
  gopls: "go install golang.org/x/tools/gopls@latest",
  "bash-language-server": "npm install -g bash-language-server",
  clangd: "install clangd with your system package manager",
  "vscode-html-language-server":
    "npm install -g vscode-langservers-extracted",
  "vscode-css-language-server":
    "npm install -g vscode-langservers-extracted",
  "vscode-json-language-server":
    "npm install -g vscode-langservers-extracted",
  "csharp-ls": "dotnet tool install --global csharp-ls",
};

function asServerList(
  value: LspServerConfig | LspServerConfig[] | undefined,
): LspServerConfig[] {
  if (value === undefined) return [];
  return Array.isArray(value) ? value : [value];
}

function commandName(command: string): string {
  const normalized = command.replace(/\\/g, "/");
  const parts = normalized.split("/");
  return parts[parts.length - 1] || command;
}

function byteLength(text: string): number {
  let bytes = 0;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (code <= 0x7f) bytes += 1;
    else if (code <= 0x7ff) bytes += 2;
    else if (code >= 0xd800 && code <= 0xdbff) {
      bytes += 4;
      i++;
    } else bytes += 3;
  }
  return bytes;
}

function line(
  text: string,
  style: Partial<OverlayOptions> = {},
  type = "doctor-row",
): TextPropertyEntry {
  return {
    text: text + "\n",
    properties: { type },
    style,
  };
}

function section(title: string): TextPropertyEntry[] {
  return [
    line("", {}, "doctor-space"),
    line(title, { fg: "syntax.keyword", bold: true }, "doctor-section"),
  ];
}

function statusRow(ok: boolean, label: string, detail: string): TextPropertyEntry {
  const glyph = ok ? "✓" : "✗";
  const color = ok ? "diagnostic.info_fg" : "diagnostic.error_fg";
  const prefix = `${glyph} ${label}`;
  return {
    text: `${prefix}  ${detail}\n`,
    properties: { type: "doctor-status", ok, label },
    inlineOverlays: [
      {
        start: 0,
        end: byteLength(prefix),
        style: { fg: color, bold: !ok },
      },
    ],
  };
}

function collectTools(config: FreshConfig, language: string): ToolProbe[] {
  const probes: Omit<ToolProbe, "exists" | "checked">[] = [];
  const lspGloballyEnabled = config.lsp_enabled !== false;

  const addServers = (
    owner: string,
    value: LspServerConfig | LspServerConfig[] | undefined,
  ) => {
    for (const server of asServerList(value)) {
      const command = server.command?.trim() ?? "";
      if (!command) continue;
      const enabled = lspGloballyEnabled && server.enabled !== false;
      probes.push({
        section: "Language servers",
        language: owner,
        command,
        label: server.name?.trim() || commandName(command),
        enabled,
        install: INSTALL_COMMANDS[commandName(command)],
      });
    }
  };

  addServers(language, config.lsp?.[language]);
  for (const [name, value] of Object.entries(config.universal_lsp ?? {})) {
    addServers(`universal:${name}`, value);
  }

  const languageConfig = config.languages?.[language];
  const formatter = languageConfig?.formatter?.command?.trim();
  if (formatter) {
    probes.push({
      section: "Format and save tools",
      language,
      command: formatter,
      label: `formatter: ${commandName(formatter)}`,
      enabled: true,
      install: INSTALL_COMMANDS[commandName(formatter)],
    });
  }
  for (const action of languageConfig?.on_save ?? []) {
    const command = action.command?.trim() ?? "";
    if (!command) continue;
    probes.push({
      section: "Format and save tools",
      language,
      command,
      label: `on save: ${commandName(command)}`,
      enabled: action.enabled !== false,
      install: INSTALL_COMMANDS[commandName(command)],
    });
  }

  return probes.map((probe) => ({ ...probe, checked: false, exists: false }));
}

async function probeTools(tools: ToolProbe[]): Promise<ToolProbe[]> {
  if (editor.workspaceTrustLevel() === "blocked") return tools;
  const unique = new Map<string, Promise<boolean>>();
  for (const tool of tools) {
    if (!tool.enabled || unique.has(tool.command)) continue;
    unique.set(tool.command, editor.commandExists(tool.command));
  }
  await Promise.all(unique.values());
  return await Promise.all(
    tools.map(async (tool) => ({
      ...tool,
      checked: tool.enabled,
      exists: !tool.enabled || (await unique.get(tool.command)!),
    })),
  );
}

function renderDoctor(
  language: string,
  tools: ToolProbe[],
): TextPropertyEntry[] {
  const authority = editor.getAuthorityLabel() || "Local";
  const trust = editor.workspaceTrustLevel() || "unknown";
  const env = editor.envActive() ? "Active environment overlay" : "System environment";
  const entries: TextPropertyEntry[] = [
    line("Workspace Doctor", { fg: "syntax.keyword", bold: true }, "doctor-title"),
    line("Read-only checks against the environment Fresh will actually use.", {
      fg: "editor.line_number_fg",
      italic: true,
    }),
    ...section("Workspace"),
    statusRow(true, "Authority", authority),
    statusRow(true, "Root", editor.getCwd()),
    statusRow(trust === "trusted", "Trust", trust),
    statusRow(true, "Environment", env),
    statusRow(language !== "", "Active language", language || "none"),
  ];

  for (const sectionName of ["Language servers", "Format and save tools"] as const) {
    const sectionTools = tools.filter((tool) => tool.section === sectionName);
    entries.push(...section(sectionName));
    if (sectionTools.length === 0) {
      entries.push(
        line("○ Nothing configured for the active language", {
          fg: "editor.line_number_fg",
          italic: true,
        }),
      );
      continue;
    }
    for (const tool of sectionTools) {
      if (!tool.enabled) {
        entries.push(
          line(`○ ${tool.label}  disabled (${tool.language})`, {
            fg: "editor.line_number_fg",
          }),
        );
        continue;
      }
      if (!tool.checked) {
        entries.push(
          line(`○ ${tool.label}  not checked (workspace blocked)`, {
            fg: "editor.line_number_fg",
          }),
        );
        continue;
      }
      entries.push(
        statusRow(
          tool.exists,
          tool.label,
          tool.exists
            ? `available in ${authority}`
            : `not found in ${authority} (${tool.language})`,
        ),
      );
      if (!tool.exists) {
        entries.push(
          line(
            tool.install
              ? `    Fix: ${tool.install}`
              : `    Fix: install '${tool.command}' in ${authority}`,
            { fg: "diagnostic.warning_fg" },
            "doctor-remediation",
          ),
        );
      }
    }
  }

  const missing = tools.filter(
    (tool) => tool.enabled && tool.checked && !tool.exists,
  ).length;
  const unchecked = tools.filter(
    (tool) => tool.enabled && !tool.checked,
  ).length;
  entries.push(...section("Summary"));
  if (unchecked > 0) {
    entries.push(
      line("○ Checks paused  Trust this workspace to probe configured tools", {
        fg: "diagnostic.warning_fg",
      }),
    );
  } else {
    entries.push(
      missing === 0
        ? statusRow(true, "Ready", "No missing active-language tools detected")
        : statusRow(false, "Action needed", `${missing} configured tool${missing === 1 ? "" : "s"} missing`),
    );
  }
  entries.push(
    line("r refresh   q close", { fg: "editor.line_number_fg" }, "doctor-hints"),
  );
  return entries;
}

async function refreshDoctor(): Promise<void> {
  if (doctorBufferId === null) return;
  const generation = ++refreshGeneration;
  const info = sourceBufferId === null ? null : editor.getBufferInfo(sourceBufferId);
  const language = info?.language ?? "";
  const config = editor.getConfig() as FreshConfig;
  editor.setVirtualBufferContent(doctorBufferId, [
    line("Workspace Doctor", { fg: "syntax.keyword", bold: true }),
    line("Checking the active authority…", { fg: "editor.line_number_fg", italic: true }),
  ]);
  const tools = await probeTools(collectTools(config, language));
  if (generation !== refreshGeneration || doctorBufferId === null) return;
  editor.setVirtualBufferContent(doctorBufferId, renderDoctor(language, tools));
}

async function workspace_doctor_open(): Promise<void> {
  if (doctorBufferId !== null) {
    await refreshDoctor();
    return;
  }
  sourceBufferId = editor.getActiveBufferId();
  const result = await editor.createVirtualBufferInExistingSplit({
    name: "*Workspace Doctor*",
    splitId: editor.getActiveSplitId(),
    mode: "workspace-doctor",
    readOnly: true,
    entries: [
      line("Workspace Doctor", { fg: "syntax.keyword", bold: true }),
      line("Checking the active authority…", {
        fg: "editor.line_number_fg",
        italic: true,
      }),
    ],
    showLineNumbers: false,
    showCursors: true,
    editingDisabled: true,
  });
  if (result === null) {
    editor.setStatus("Workspace Doctor could not open");
    return;
  }
  doctorBufferId = result.bufferId;
  await refreshDoctor();
}
registerHandler("workspace_doctor_open", workspace_doctor_open);

function workspace_doctor_close(): void {
  if (doctorBufferId !== null) editor.closeBuffer(doctorBufferId);
  doctorBufferId = null;
  sourceBufferId = null;
  refreshGeneration++;
}
registerHandler("workspace_doctor_close", workspace_doctor_close);

function workspace_doctor_refresh(): void {
  void refreshDoctor();
}
registerHandler("workspace_doctor_refresh", workspace_doctor_refresh);

editor.on("buffer_closed", (data) => {
  if (data.buffer_id === doctorBufferId) {
    doctorBufferId = null;
    sourceBufferId = null;
    refreshGeneration++;
  }
});

editor.defineMode(
  "workspace-doctor",
  [
    ["q", "workspace_doctor_close"],
    ["r", "workspace_doctor_refresh"],
  ],
  true,
  false,
  true,
);

editor.registerCommand(
  "Workspace Doctor",
  "Inspect workspace authority, language servers, formatters, and save tools",
  "workspace_doctor_open",
);
