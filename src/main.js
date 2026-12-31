import en from "./i18n/en.js";
import es from "./i18n/es.js";
import fr from "./i18n/fr.js";
import de from "./i18n/de.js";
import ru from "./i18n/ru.js";
import {
  TEMPLATE_CHECKSUM_FIELDS,
  TEMPLATE_DEPOT_FIELDS,
  TEMPLATE_SINGLE_FIELDS,
  renderTemplateOutput as renderTemplateOutputShared,
} from "./template_engine.js";

const tabs = document.querySelectorAll(".tab");
const panels = document.querySelectorAll(".tab-content");
const qrLoginToggle = document.getElementById("qr-login-toggle");
const appIdInput = document.getElementById("appid");
const osDropdown = document.getElementById("os-dropdown");
const gameLanguageSelect = document.getElementById("game-language-select");
const advancedDepotsButton = document.querySelector(".advanced-depots-button");
const advancedSummary = document.getElementById("advanced-summary");
const advancedOverlay = document.querySelector(".advanced-depots-overlay");
const advancedAppLabel = document.getElementById("advanced-app");
const advancedDepotList = document.getElementById("advanced-depot-list");
const advancedBuildInput = document.getElementById("advanced-build-input");
const advancedError = document.getElementById("advanced-error");
const advancedSteamDbButton = document.querySelector(".advanced-steamdb-button");
const advancedClearButton = document.querySelector(".advanced-clear-button");
const advancedDoneButton = document.querySelector(".advanced-done-button");
const branchDropdown = document.getElementById("branch-dropdown");
const branchOptionsContainer = document.getElementById("branch-options");
const branchAddInput = document.getElementById("branch-add-input");
const branchAddButton = document.getElementById("branch-add-button");
const steamUsernameInput = document.getElementById("steam-username");
const steamPasswordInput = document.getElementById("steam-password");
const startButton = document.querySelector(".start-button");
const openOutputButton = document.querySelector(".open-output-button");
const addToQueueButton = document.querySelector(".add-to-queue");
const clearQueueButton = document.querySelector(".queue-clear-button");
const queueList = document.getElementById("queue-list");
const consoleOutput = document.querySelector(".console-output");
const qrModalOverlay = document.querySelector(".qr-modal-overlay");
const qrModalOutput = document.querySelector(".qr-modal-output");
const qrCopyButton = document.querySelector(".qr-copy-button");
const qrCancelButton = document.querySelector(".qr-cancel-button");
const settingsButton = document.querySelector(".settings-button");
const settingsModalOverlay = document.querySelector(".settings-modal-overlay");
const settingsCloseButton = document.querySelector(".settings-close-button");
const settingsTabs = document.querySelectorAll(".settings-tab");
const settingsPanels = document.querySelectorAll(".settings-panel");
const skipCompressionToggle = document.getElementById("skip-compression-toggle");
const compressionLevelSelect = document.getElementById("compression-level-select");
const verifyDownloadToggle = document.getElementById("verify-download-toggle");
const appidFileToggle = document.getElementById("appid-file-toggle");
const testArchiveToggle = document.getElementById("test-archive-toggle");
const checksumFileToggle = document.getElementById("checksum-file-toggle");
const checksumFileForcedNote = document.getElementById("checksum-file-forced");
const outputDirToggle = document.getElementById("output-dir-toggle");
const outputDirInput = document.getElementById("output-dir-input");
const outputDirBrowse = document.getElementById("output-dir-browse");
const outputDirStatus = document.getElementById("output-dir-status");
const compressionPasswordToggle = document.getElementById(
  "compression-password-toggle",
);
const compressionPasswordInput = document.getElementById(
  "compression-password-input",
);
const customCompressionArgsInput = document.getElementById("custom-compression-args");
const splitArchiveToggle = document.getElementById("split-archive-toggle");
const splitSizePreset = document.getElementById("split-size-preset");
const splitCustomRow = document.getElementById("split-custom-row");
const splitCustomSize = document.getElementById("split-custom-size");
const splitCustomUnit = document.getElementById("split-custom-unit");
const splitCustomWarning = document.getElementById("split-custom-warning");
const defaultQrToggle = document.getElementById("default-qr-toggle");
const languageSelect = document.getElementById("language-select");
const saveLoginButton = document.querySelector(".save-login-button");
const deleteLoginButton = document.querySelector(".settings-delete-login-button");
const updateBanner = document.getElementById("update-banner");
const updateBannerText = document.getElementById("update-banner-text");
const updateBannerDownload = document.getElementById("update-banner-download");
const updateBannerSkip = document.getElementById("update-banner-skip");
const updateBannerDismiss = document.getElementById("update-banner-dismiss");
const checkUpdateButton = document.getElementById("settings-check-update");
const updateStatusLabel = document.getElementById("settings-update-status");
const settingsVersionLabel = document.getElementById("settings-version");
const steamGuardModalOverlay = document.querySelector(".steam-guard-modal-overlay");
const steamGuardCancelButton = document.querySelector(".steam-guard-cancel");
const steamGuardEmailOverlay = document.querySelector(".steam-guard-email-overlay");
const steamGuardEmailMessage = document.querySelector(".steam-guard-email-message");
const steamGuardEmailInput = document.querySelector(".steam-guard-email-input");
const steamGuardEmailSubmitButton = document.querySelector(
  ".steam-guard-email-submit",
);
const steamGuardEmailCancelButton = document.querySelector(".steam-guard-email-cancel");
const steamGuardEmailStatus = document.querySelector(".steam-guard-email-status");
const steamGuardCodeTitle = document.querySelector(".steam-guard-code-title");
const steamGuardCodeIcon = document.querySelector(".steam-guard-code-icon");
const templateEditorButton = document.querySelector(".template-editor-button");
const templateModalOverlay = document.querySelector(".template-modal-overlay");
const templateCloseButton = document.querySelector(".template-close-button");
const templateBlocksContainer = document.querySelector(".template-blocks");
const templateBlockSelect = document.querySelector(".template-block-select");
const templateAddBlockButton = document.querySelector(".template-add-block-button");
const templateLoadButton = document.querySelector(".template-load-button");
const templateSaveButton = document.querySelector(".template-save-button");
const templateOpenFolderButton = document.querySelector(".template-open-folder-button");
const templateUnsavedNotice = document.querySelector(".template-unsaved-notice");
const profileDropdown = document.getElementById("profile-dropdown");
const profileOptionsContainer = document.querySelector(".template-profile-panel");
const uploaderNameInput = document.getElementById("uploader-name-input");
const uploadDateInput = document.getElementById("upload-date-input");
const uploadDateTodayToggle = document.getElementById("upload-date-today-toggle");
const uploadDateFormatRow = document.getElementById("upload-date-format-row");
const uploadDateFormatSelect = document.getElementById("upload-date-format-select");
const templateLoadInput = document.querySelector(".template-load-input");
const templateCopyButton = document.querySelector(".template-copy-button");
const templatePreviewOutput = document.querySelector(".template-preview-output");
const templatePreviewMeta = document.querySelector(".template-preview-meta");
const templateStatus = document.querySelector(".template-status");
const templateSaveOverlay = document.querySelector(".template-save-overlay");
const templateSaveNameInput = document.getElementById("template-save-name");
const templateSaveError = document.querySelector(".template-save-error");
const templateSaveConfirmButton = document.querySelector(".template-save-confirm");
const templateSaveCancelButton = document.querySelector(".template-save-cancel");
const templateGenericConfirmOverlay = document.querySelector(".template-generic-confirm-overlay");
const templateGenericConfirmTitle = document.querySelector(".template-generic-confirm-title");
const templateGenericConfirmMessage = document.querySelector(".template-generic-confirm-message");
const templateGenericConfirmYes = document.querySelector(".template-generic-confirm-yes");
const templateGenericConfirmNo = document.querySelector(".template-generic-confirm-no");
const outputConflictOverlay = document.querySelector(".output-conflict-overlay");
const outputConflictMessage = document.querySelector(".output-conflict-message");
const outputConflictPath = document.querySelector(".output-conflict-path");
const outputConflictOverwriteButton = document.querySelector(
  ".output-conflict-overwrite",
);
const outputConflictCopyButton = document.querySelector(".output-conflict-copy");
const outputConflictCancelButton = document.querySelector(
  ".output-conflict-cancel",
);

const jobState = {
  jobs: new Map(),
  runningJobId: null,
  selectedJobId: null,
  order: [],
};

const authState = {
  rememberedUsername: null,
  savedLogin: null,
};

const COMPRESSION_LEVELS = ["ultra", "maximum", "normal", "fast"];

const settingsState = {
  skipCompression: false,
  // 7-Zip level; Ultra matches every release before the setting existed.
  compressionLevel: "ultra",
  // Compare the downloaded files to Steam's checksums before packing.
  verifyDownload: false,
  // Add steam_appid.txt to games that don't come with one.
  addAppidFile: false,
  // Verify the archive (7z t) before the uncompressed copy is deleted.
  testArchive: false,
  // Write <archive>.sha256 next to the finished archive.
  createChecksumFile: false,
  compressionPasswordEnabled: false,
  compressionPassword: "",
  customCompressionArgs: "",
  splitArchiveEnabled: false,
  // 7-Zip volume size token, e.g. "1g", "4700m", "10g". When the preset is
  // "custom", this is derived from splitCustomSize + splitCustomUnit.
  splitSizePreset: "1g",
  splitCustomSize: "",
  splitCustomUnit: "m",
  defaultQrLogin: false,
  language: "en",
  // Global uploader handle, inserted into the {{username}} token by any profile
  // (built-in crew or custom) that references it.
  uploaderName: "",
  // Upload date fed into the {{upload_date}} token. When `uploadDateUseToday`
  // is on, today's date (formatted per `uploadDateFormat`) overrides the manual
  // text; otherwise the literal `uploadDate` text is used verbatim.
  uploadDate: "",
  uploadDateUseToday: false,
  // Date format used when `uploadDateUseToday` is on. One of "long" (Month DD,
  // YYYY), "iso" (YYYY-MM-DD), or "dmy" (DD/MM/YYYY).
  uploadDateFormat: "long",
  // Names of the template profiles selected for generation. Built-in "standard"
  // and "crew" are always available; custom profiles live on disk. Each selected
  // profile produces its own .txt next to a job's output.
  selectedProfiles: ["standard"],
  // Version the user chose to skip via the update banner ("Skip this version").
  // The banner won't show again until a release newer than this appears.
  skippedUpdateVersion: null,
  // Custom output directory. The operative value is owned by the backend
  // (persisted in AppData, read by resolve_outputs_dir); these two fields just
  // mirror it so the Settings UI can render instantly on open before the
  // backend value is fetched/reconciled. `outputDirEnabled` is the checkbox;
  // `outputDir` is the chosen path. Empty path with the box checked = invalid.
  outputDirEnabled: false,
  outputDir: "",
};

const outputConflictState = {
  jobId: null,
  outputName: "",
  outputPath: "",
  busy: false,
};

const steamGuardEmailState = {
  // "email", or "app" for a code from the authenticator app.
  kind: "email",
  jobId: null,
  provider: "",
  busy: false,
};

const steamGuardEmailRetryState = {
  jobId: null,
  requested: false,
};

const LOG_LINE_CAP = 10000;
const LOG_TRIM_MARGIN = 1000;
const CONSOLE_FLUSH_INTERVAL_MS = 120;

let activeTab =
  document.querySelector(".tab.active")?.dataset.tab || "queue";

const consoleRenderState = {
  jobId: null,
  renderedLines: 0,
  needsFullRender: true,
  timer: null,
};

// Translation tables live in src/i18n/<lang>.js (one file per language) so
// additions and drift are reviewable per-language instead of buried in this
// file. The t() lookup and en-fallback behavior are unchanged.
const translations = { en, es, fr, de, ru };

const osLabelKeys = {
  "Windows x64": "os.windowsX64",
  "Windows x86": "os.windowsX86",
  "Linux x64": "os.linuxX64",
  "Linux x86": "os.linuxX86",
  Linux: "os.linux",
  macOS: "os.macos",
  "macOS x64": "os.macosX64",
};

const qrWaitingTextValues = Object.values(translations)
  .map((entry) => entry["qr.waiting"])
  .filter(Boolean);

const t = (key, vars = {}) => {
  const table = translations[settingsState.language] ?? translations.en;
  const template = table[key] ?? translations.en[key];
  if (!template) {
    return key;
  }
  return template.replace(/\{\{(\w+)\}\}/g, (_, name) => {
    if (Object.prototype.hasOwnProperty.call(vars, name)) {
      return String(vars[name]);
    }
    return "";
  });
};

const formatStatus = (status) => {
  const translated = t(`queue.status.${status}`);
  return translated || status;
};

const formatOsLabel = (osValue) => {
  const key = osLabelKeys[osValue];
  return key ? t(key) : osValue;
};

// Template engine constants and the renderer itself live in
// template_engine.js (shared with the JS↔Rust parity check).

// Fields sourced from settings rather than job metadata. `username` renders
// blank when the "Uploader name" setting is empty; the chip tooltip notes this.
const TEMPLATE_CREW_ONLY_FIELDS = new Set(["username", "upload_date"]);

// Whether a crew-only field currently resolves to a value from Settings. Drives
// the chip's "unset" (dashed/dimmed) styling: the chip looks unfilled only while
// its backing setting is empty, and flips to the normal solid style once a value
// is entered. Non-crew fields are always considered populated.
const isCrewFieldPopulated = (field) => {
  switch (field) {
    case "username":
      return (settingsState.uploaderName || "").trim() !== "";
    case "upload_date":
      return resolveUploadDate().trim() !== "";
    default:
      return true;
  }
};

// i18n description key per token, shown as a chip tooltip so users know what a
// token does without leaving the editor. Keyed by field name so the chip rows
// (built by iterating the field arrays above) can never drift from the engine.
const templateFieldDescKey = (field) => `template.help.field.${field}`;

// Default test metadata for template preview when no job has been run
const TEMPLATE_DEFAULT_METADATA = {
  game_name: "Balatro",
  os: "Win64",
  branch: "Public",
  build_datetime_utc: "February 24, 2025 - 22:02:36 UTC",
  build_id: "4851806656204679952",
  app_id: "2379780",
  game_description:
    "Balatro is a hypnotically satisfying deckbuilder where you play illegal poker hands.",
  website: "https://www.playbalatro.com",
  primary_depot_id: "2379781",
  primary_manifest_id: "4851806656204679952",
  depots: [
    {
      depot_id: "228989",
      depot_name: "Steamworks Common Redistributables",
      manifest_id: "7206221393165260579",
    },
    {
      depot_id: "2379781",
      depot_name: "Balatro",
      manifest_id: "4851806656204679952",
    },
  ],
  sha256: "3f1c9a7e5b2d8046c1e9f7a3b5d20846e7c9a1f35b8d2046ce91f7a3b5d28046",
  checksums: [
    {
      file_name: "Balatro.7z",
      sha256: "3f1c9a7e5b2d8046c1e9f7a3b5d20846e7c9a1f35b8d2046ce91f7a3b5d28046",
    },
  ],
};

const TEMPLATE_BLOCK_TYPES = [
  { type: "title", labelKey: "template.block.title" },
  { type: "version", labelKey: "template.block.version" },
  { type: "depot_list", labelKey: "template.block.depot_list" },
  { type: "checksum_list", labelKey: "template.block.checksum_list" },
  { type: "free_text", labelKey: "template.block.free_text" },
  { type: "uploaded_version", labelKey: "template.block.uploaded_version" },
  { type: "advertise_omnipacker", labelKey: "template.block.advertise_omnipacker" },
];

const TEMPLATE_DEFAULTS = {
  title: {
    template:
      "[url=][color=white][b]{{game_name}} [{{os}}] [Branch: {{branch}}] (Clean Steam Files)[/b][/color][/url]",
  },
  version: {
    template:
      "[size=85][color=white][b]Version:[/b] [i]{{build_datetime_utc}} [Build {{build_id}}][/i][/color][/size]",
  },
  depot_list: {
    title: "\"[color=white]Depots & Manifests[/color]\"",
    lineTemplate: "{{depot_id}} - {{depot_name}} [Manifest {{manifest_id}}]",
    useCodeBlock: true,
  },
  checksum_list: {
    title: "\"[color=white]Checksums (SHA-256)[/color]\"",
    lineTemplate: "{{file_name}}: {{sha256}}",
    useCodeBlock: true,
  },
  free_text: {
    text: "",
  },
  uploaded_version: {
    template:
      "[color=white][b]Uploaded version:[/b] [i]{{build_datetime_utc}} [Build {{build_id}}][/i][/color]",
  },
  advertise_omnipacker: {
    // Fixed-content block; renders OMNIPACKER_CREDIT with no editable fields.
  },
};

const templateState = {
  blocks: [],
  metadata: null,
  // Name of the profile currently loaded in the editor scratchpad.
  editorProfileName: "standard",
  // True when the scratchpad has unsaved edits relative to the loaded profile.
  dirty: false,
};

let templateBlockSequence = 0;

const createTemplateBlockId = () => {
  if (typeof crypto !== "undefined" && crypto.randomUUID) {
    return crypto.randomUUID();
  }
  templateBlockSequence += 1;
  return `template-block-${Date.now()}-${templateBlockSequence}`;
};

const createTemplateBlock = (type) => ({
  id: createTemplateBlockId(),
  type,
  config: { ...(TEMPLATE_DEFAULTS[type] || {}) },
});

const createStandardTemplate = () => [
  createTemplateBlock("title"),
  createTemplateBlock("version"),
  createTemplateBlock("depot_list"),
  createTemplateBlock("uploaded_version"),
];

// Store-header body for the crew preset. `{{upload_date}}` is fed by the global
// "Upload date" setting (manual text or today's date). Kept in sync with
// CREW_HEADER_FREETEXT in template_renderer.rs.
const CREW_HEADER_FREETEXT =
  "[img]https://steamcdn-a.akamaihd.net/steam/apps/{{app_id}}/header.jpg[/img]\n\n\n" +
  "[color=red][b]About This Game:[/b][/color]\n" +
  "[img]https://steamstore-a.akamaihd.net/public/images/v6/maincol_gradient_rule.png[/img]\n" +
  "{{game_description}}\n\n" +
  "[color=red][b]Official Site:[/b][/color]\n" +
  "[url]https://store.steampowered.com/app/{{app_id}}/[/url]\n" +
  "[url]{{website}}[/url]\n\n" +
  "[color=red][b]Download Links:[/b][/color]\n" +
  "[list][color=yellow][b]Mirror 1[/b][/color]\n" +
  "[url=][color=cyan]{{game_name}}[/color] | [color=#FF8000]{{upload_date}}[/color][/url] " +
  "[i]< uploaded by {{username}} >[/i][/list]\n\n\n" +
  "[color=red][b]{{game_name}}[/b][/color]";

const createCrewTemplate = () => {
  const header = createTemplateBlock("free_text");
  header.config = { text: CREW_HEADER_FREETEXT };
  return [header, createTemplateBlock("depot_list"), createTemplateBlock("uploaded_version")];
};

// Built-in profile names. These are synthesized here, never written to disk,
// and cannot be overwritten or deleted (the backend rejects them too).
const BUILTIN_PROFILE_NAMES = ["standard", "crew"];

const isBuiltinProfileName = (name) =>
  BUILTIN_PROFILE_NAMES.some(
    (builtin) => builtin.toLowerCase() === String(name || "").trim().toLowerCase()
  );

// Display label for a profile. Built-ins are stored lowercase ("standard",
// "crew") so they map to reserved names everywhere; capitalize them for display
// only. Custom profiles keep their saved name as-is.
const profileDisplayName = (name) => {
  const value = String(name || "");
  if (isBuiltinProfileName(value)) {
    return value.charAt(0).toUpperCase() + value.slice(1).toLowerCase();
  }
  return value;
};

// Mirrors the backend sanitize_filename: keeps alphanumerics, dash, underscore;
// everything else becomes `_`; trims leading/trailing `_`; empty -> "profile".
// Used so a profile name maps to the same on-disk file the backend writes.
const sanitizeProfileFilename = (name) => {
  const sanitized = String(name || "").replace(/[^A-Za-z0-9_-]/gu, "_");
  const trimmed = sanitized.replace(/^_+|_+$/g, "");
  return trimmed || "profile";
};

// Returns the built-in profile blocks for a given name (deep-cloned by the
// builders), or null if the name isn't a built-in.
const createBuiltinProfileBlocks = (name) => {
  const key = String(name || "").trim().toLowerCase();
  if (key === "standard") {
    return createStandardTemplate();
  }
  if (key === "crew") {
    return createCrewTemplate();
  }
  return null;
};

// The profile library: built-ins followed by saved custom profiles loaded from
// disk. Each entry: { name, builtin, payload }.
const profileState = {
  profiles: [],
};

const getBuiltinProfiles = () =>
  BUILTIN_PROFILE_NAMES.map((name) => ({
    name,
    builtin: true,
    payload: serializeTemplateBlocks(createBuiltinProfileBlocks(name)),
  }));

const findProfile = (name) =>
  profileState.profiles.find(
    (profile) => profile.name.toLowerCase() === String(name || "").trim().toLowerCase()
  ) || null;

// Loads saved profiles from the backend and rebuilds the library (built-ins +
// disk profiles). Falls back to built-ins only when the backend is unavailable.
const refreshProfileLibrary = async () => {
  let stored = [];
  if (tauriInvoke) {
    try {
      const result = await tauriInvoke("list_profiles");
      if (Array.isArray(result)) {
        stored = result
          .filter((entry) => entry && typeof entry.name === "string")
          .map((entry) => ({
            name: entry.name,
            builtin: false,
            payload: entry.payload,
          }));
      }
    } catch (error) {
      console.debug("[OmniPacker] Failed to list profiles:", error);
    }
  }
  profileState.profiles = [...getBuiltinProfiles(), ...stored];

  // Drop any generation selections whose profile no longer exists, but always
  // keep at least "standard" selected so a job still produces a template.
  const valid = new Set(profileState.profiles.map((p) => p.name));
  settingsState.selectedProfiles = settingsState.selectedProfiles.filter((name) =>
    valid.has(name)
  );
  if (settingsState.selectedProfiles.length === 0) {
    settingsState.selectedProfiles = ["standard"];
  }
  saveSettings();
  syncChecksumFileToggle();
};

const setTemplateStatus = (message) => {
  if (templateStatus) {
    templateStatus.textContent = message || "";
  }
};

const syncTemplatePreviewMeta = () => {
  if (!templatePreviewMeta) {
    return;
  }
  if (templateState.metadata) {
    templatePreviewMeta.textContent = t("template.preview.metaReady");
  } else {
    templatePreviewMeta.textContent = t("template.preview.metaDefault");
  }
};

const populateTemplateBlockSelect = () => {
  if (!templateBlockSelect) {
    return;
  }
  const currentValue = templateBlockSelect.value;
  templateBlockSelect.innerHTML = "";
  TEMPLATE_BLOCK_TYPES.forEach((blockType) => {
    const option = document.createElement("option");
    option.value = blockType.type;
    option.textContent = t(blockType.labelKey);
    templateBlockSelect.appendChild(option);
  });
  if (currentValue) {
    templateBlockSelect.value = currentValue;
  }
};

const loadTemplateMetadata = async () => {
  if (!tauriInvoke) {
    templateState.metadata = null;
    syncTemplatePreviewMeta();
    return;
  }
  try {
    const metadata = await tauriInvoke("get_template_metadata");
    templateState.metadata = metadata || null;
  } catch (error) {
    templateState.metadata = null;
  }
  syncTemplatePreviewMeta();
};

// Marks the editor scratchpad as modified relative to the loaded profile and
// reflects it in the unsaved notice. Edits are not persisted to disk until the
// user explicitly saves a profile.
const markScratchpadDirty = () => {
  templateState.dirty = true;
  syncUnsavedNotice();
};

const syncUnsavedNotice = () => {
  if (templateUnsavedNotice) {
    templateUnsavedNotice.hidden = !templateState.dirty;
  }
};

// Loads a profile's blocks into the editor scratchpad and marks it clean.
const loadProfileIntoEditor = (name) => {
  const profile = findProfile(name);
  let blocks;
  if (profile) {
    try {
      blocks = parseTemplatePayload(profile.payload);
    } catch (error) {
      blocks = createBuiltinProfileBlocks("standard");
    }
  } else {
    blocks = createBuiltinProfileBlocks("standard");
    name = "standard";
  }
  templateState.blocks = blocks;
  templateState.editorProfileName = profile ? profile.name : name;
  templateState.dirty = false;
  syncUnsavedNotice();
  renderTemplateBuilder();
  renderTemplatePreview();
  renderProfileOptions();
  updateProfileSummary();
};

// Guards a scratchpad-discarding action (switching the edited profile or
// closing the editor) with a confirm when there are unsaved changes. Returns
// true when it is safe to proceed.
const confirmDiscardScratchpad = async () => {
  if (!templateState.dirty) {
    return true;
  }
  return openGenericConfirm(
    t("template.unsavedConfirm.title"),
    t("template.unsavedConfirm.message")
  );
};

const openTemplateEditor = async () => {
  templateModalOverlay?.classList.add("active");
  await refreshProfileLibrary();
  // Load the first selected profile (or standard) into the editor on open.
  const initial =
    settingsState.selectedProfiles.find((name) => findProfile(name)) ||
    "standard";
  loadProfileIntoEditor(initial);
  populateTemplateBlockSelect();
  renderProfileOptions();
  updateProfileSummary();
  setTemplateStatus(t("template.status.ready"));
  await loadTemplateMetadata();
  renderTemplateBuilder();
  renderTemplatePreview();
};

const closeTemplateEditor = async () => {
  if (!(await confirmDiscardScratchpad())) {
    return;
  }
  templateState.dirty = false;
  syncUnsavedNotice();
  templateModalOverlay?.classList.remove("active");
};

const moveTemplateBlock = (index, direction) => {
  const nextIndex = index + direction;
  if (
    nextIndex < 0 ||
    nextIndex >= templateState.blocks.length ||
    index < 0
  ) {
    return;
  }
  const [block] = templateState.blocks.splice(index, 1);
  templateState.blocks.splice(nextIndex, 0, block);
  markScratchpadDirty();
  renderTemplateBuilder();
  renderTemplatePreview();
};

const removeTemplateBlock = (index) => {
  if (index < 0 || index >= templateState.blocks.length) {
    return;
  }
  templateState.blocks.splice(index, 1);
  markScratchpadDirty();
  renderTemplateBuilder();
  renderTemplatePreview();
};

const updateTemplateBlockConfig = (blockId, updates) => {
  const target = templateState.blocks.find((block) => block.id === blockId);
  if (!target) {
    return;
  }
  target.config = { ...target.config, ...updates };
  markScratchpadDirty();
  renderTemplatePreview();
};

const addTemplateBlock = (type) => {
  const selected = TEMPLATE_BLOCK_TYPES.find((block) => block.type === type);
  if (!selected) {
    return;
  }
  templateState.blocks.push(createTemplateBlock(type));
  markScratchpadDirty();
  renderTemplateBuilder();
  renderTemplatePreview();
};

// Inserts `{{field}}` into `input` at the caret (or appends to the end if the
// input isn't focused), then persists via the block's existing config key.
const insertTemplateToken = (input, blockId, configKey, field) => {
  const token = `{{${field}}}`;
  const focused = document.activeElement === input;
  const start = focused ? input.selectionStart : input.value.length;
  const end = focused ? input.selectionEnd : input.value.length;
  const next = input.value.slice(0, start) + token + input.value.slice(end);
  input.value = next;
  input.focus();
  const caret = start + token.length;
  input.setSelectionRange(caret, caret);
  updateTemplateBlockConfig(blockId, { [configKey]: next });
};

// Builds a row of click-to-insert token chips beneath a block's text input, one
// per field the block accepts. Iterating the field arrays keeps the chips in
// lockstep with the render engine (add a field there -> a chip appears here).
const appendTemplateChipRow = (parentEl, input, blockId, configKey, fields) => {
  const row = document.createElement("div");
  row.className = "template-chip-row";

  const hint = document.createElement("span");
  hint.className = "template-chip-hint";
  hint.textContent = t("template.help.chipHint");
  row.appendChild(hint);

  fields.forEach((field) => {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "template-chip";
    chip.textContent = `{{${field}}}`;
    const crewOnly = TEMPLATE_CREW_ONLY_FIELDS.has(field);
    // Only show the "unset" (dashed/dimmed) treatment while the backing setting
    // is empty; once a value is entered in Settings the chip looks like the rest.
    if (crewOnly && !isCrewFieldPopulated(field)) {
      chip.classList.add("template-chip-crew");
    }
    const desc = t(templateFieldDescKey(field));
    chip.title = crewOnly ? `${desc} ${t("template.help.crewOnly")}` : desc;
    // mousedown + preventDefault keeps the text input focused so the caret
    // position survives the click (a plain click would steal focus first).
    chip.addEventListener("mousedown", (event) => {
      event.preventDefault();
      insertTemplateToken(input, blockId, configKey, field);
    });
    row.appendChild(chip);
  });

  parentEl.appendChild(row);
};

const renderTemplateBuilder = () => {
  if (!templateBlocksContainer) {
    return;
  }
  templateBlocksContainer.innerHTML = "";

  templateState.blocks.forEach((block, index) => {
    const blockEl = document.createElement("div");
    blockEl.className = "template-block";

    const header = document.createElement("div");
    header.className = "template-block-header";

    const title = document.createElement("div");
    title.textContent = t(`template.block.${block.type}`);

    const actions = document.createElement("div");
    actions.className = "template-block-actions";

    const upButton = document.createElement("button");
    upButton.type = "button";
    upButton.textContent = "Up";
    upButton.title = t("template.action.up");
    upButton.disabled = index === 0;
    upButton.addEventListener("click", () => moveTemplateBlock(index, -1));

    const downButton = document.createElement("button");
    downButton.type = "button";
    downButton.textContent = "Down";
    downButton.title = t("template.action.down");
    downButton.disabled = index === templateState.blocks.length - 1;
    downButton.addEventListener("click", () => moveTemplateBlock(index, 1));

    const removeButton = document.createElement("button");
    removeButton.type = "button";
    removeButton.textContent = "X";
    removeButton.title = t("template.action.remove");
    removeButton.addEventListener("click", () => removeTemplateBlock(index));

    actions.appendChild(upButton);
    actions.appendChild(downButton);
    actions.appendChild(removeButton);

    header.appendChild(title);
    header.appendChild(actions);
    blockEl.appendChild(header);

    if (block.type === "title" || block.type === "version" || block.type === "uploaded_version") {
      const field = document.createElement("div");
      field.className = "template-block-field";
      const label = document.createElement("label");
      label.textContent = t("template.field.template");
      const input = document.createElement("input");
      input.type = "text";
      input.value = block.config.template || "";
      input.addEventListener("input", () =>
        updateTemplateBlockConfig(block.id, { template: input.value })
      );
      field.appendChild(label);
      field.appendChild(input);
      appendTemplateChipRow(field, input, block.id, "template", TEMPLATE_SINGLE_FIELDS);
      blockEl.appendChild(field);
    }

    if (block.type === "free_text") {
      const field = document.createElement("div");
      field.className = "template-block-field";
      const label = document.createElement("label");
      label.textContent = t("template.field.text");
      const textarea = document.createElement("textarea");
      textarea.value = block.config.text || "";
      textarea.addEventListener("input", () =>
        updateTemplateBlockConfig(block.id, { text: textarea.value })
      );
      field.appendChild(label);
      field.appendChild(textarea);
      appendTemplateChipRow(field, textarea, block.id, "text", TEMPLATE_SINGLE_FIELDS);
      blockEl.appendChild(field);
    }

    if (block.type === "depot_list" || block.type === "checksum_list") {
      const isChecksums = block.type === "checksum_list";
      const titleField = document.createElement("div");
      titleField.className = "template-block-field";
      const titleLabel = document.createElement("label");
      titleLabel.textContent = t("template.field.depotTitle");
      const titleInput = document.createElement("input");
      titleInput.type = "text";
      titleInput.value = block.config.title || "";
      titleInput.addEventListener("input", () =>
        updateTemplateBlockConfig(block.id, { title: titleInput.value })
      );
      titleField.appendChild(titleLabel);
      titleField.appendChild(titleInput);
      blockEl.appendChild(titleField);

      const lineField = document.createElement("div");
      lineField.className = "template-block-field";
      const lineLabel = document.createElement("label");
      lineLabel.textContent = t(
        isChecksums ? "template.field.checksumLine" : "template.field.depotLine",
      );
      const lineInput = document.createElement("input");
      lineInput.type = "text";
      lineInput.value = block.config.lineTemplate || "";
      lineInput.addEventListener("input", () =>
        updateTemplateBlockConfig(block.id, { lineTemplate: lineInput.value })
      );
      lineField.appendChild(lineLabel);
      lineField.appendChild(lineInput);
      appendTemplateChipRow(
        lineField,
        lineInput,
        block.id,
        "lineTemplate",
        isChecksums ? TEMPLATE_CHECKSUM_FIELDS : TEMPLATE_DEPOT_FIELDS,
      );
      blockEl.appendChild(lineField);

      const codeRow = document.createElement("label");
      codeRow.className = "checkbox-row";
      const codeToggle = document.createElement("input");
      codeToggle.type = "checkbox";
      codeToggle.checked = Boolean(block.config.useCodeBlock);
      codeToggle.addEventListener("change", () =>
        updateTemplateBlockConfig(block.id, { useCodeBlock: codeToggle.checked })
      );
      const codeLabel = document.createElement("span");
      codeLabel.textContent = t("template.field.useCode");
      codeRow.appendChild(codeToggle);
      codeRow.appendChild(codeLabel);
      blockEl.appendChild(codeRow);

      // The block disappears from the output when there is nothing to list,
      // so say when that happens instead of leaving an unexplained gap.
      if (isChecksums) {
        const hint = document.createElement("span");
        hint.className = "settings-hint";
        hint.textContent = t("template.help.checksumList");
        blockEl.appendChild(hint);
      }
    }

    templateBlocksContainer.appendChild(blockEl);
  });
};

// Renders the block list with the shared engine (template_engine.js), feeding
// in the settings-sourced values ({{username}}/{{upload_date}}) and the i18n
// error formatter. The engine itself is pure and shared with the JS↔Rust
// parity check.
const renderTemplateOutput = (blocks, metadata) =>
  renderTemplateOutputShared(blocks, metadata, {
    username: settingsState.uploaderName || "",
    uploadDate: resolveUploadDate(),
    // Preview shows "now"; real jobs stamp the time they finish packing.
    uploadDateTimeUtc: formatUtcDateTime(new Date()),
    formatError: t,
  });

// Same "February 24, 2025 - 22:02:36 UTC" style the backend writes.
const formatUtcDateTime = (date) => {
  const months = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];
  const pad = (n) => String(n).padStart(2, "0");
  return `${months[date.getUTCMonth()]} ${date.getUTCDate()}, ${date.getUTCFullYear()} - ${pad(
    date.getUTCHours(),
  )}:${pad(date.getUTCMinutes())}:${pad(date.getUTCSeconds())} UTC`;
};

const renderTemplatePreview = () => {
  if (!templatePreviewOutput) {
    return;
  }

  // Use fallback test metadata if no job metadata is available
  const metadata = templateState.metadata || TEMPLATE_DEFAULT_METADATA;

  const result = renderTemplateOutput(templateState.blocks, metadata);
  if (result.error) {
    templatePreviewOutput.value = result.error;
    templatePreviewOutput.classList.add("is-error");
    if (templateCopyButton) {
      templateCopyButton.disabled = true;
    }
    return;
  }

  templatePreviewOutput.value = result.output;
  templatePreviewOutput.classList.remove("is-error");
  if (templateCopyButton) {
    templateCopyButton.disabled = false;
  }
};

const serializeTemplateBlocks = (blocks) => ({
  version: 1,
  blocks: blocks.map((block) => ({
    type: block.type,
    config: block.config,
  })),
});

const serializeTemplate = () => serializeTemplateBlocks(templateState.blocks);

const parseTemplatePayload = (payload) => {
  if (!payload || !Array.isArray(payload.blocks)) {
    throw new Error(t("template.error.invalidFile"));
  }
  const parsedBlocks = payload.blocks.map((block) => {
    if (!block || typeof block.type !== "string") {
      throw new Error(t("template.error.invalidFile"));
    }
    if (!TEMPLATE_DEFAULTS[block.type]) {
      throw new Error(t("template.error.invalidFile"));
    }
    const config = block.config && typeof block.config === "object" ? block.config : {};
    let sanitized = {};
    if (block.type === "title" || block.type === "version" || block.type === "uploaded_version") {
      sanitized = {
        template:
          typeof config.template === "string"
            ? config.template
            : TEMPLATE_DEFAULTS[block.type].template,
      };
    } else if (block.type === "free_text") {
      sanitized = {
        text:
          typeof config.text === "string"
            ? config.text
            : TEMPLATE_DEFAULTS.free_text.text,
      };
    } else if (block.type === "advertise_omnipacker") {
      sanitized = {};
    } else if (block.type === "depot_list" || block.type === "checksum_list") {
      const defaults = TEMPLATE_DEFAULTS[block.type];
      sanitized = {
        title: typeof config.title === "string" ? config.title : defaults.title,
        lineTemplate:
          typeof config.lineTemplate === "string"
            ? config.lineTemplate
            : defaults.lineTemplate,
        useCodeBlock:
          typeof config.useCodeBlock === "boolean"
            ? config.useCodeBlock
            : defaults.useCodeBlock,
      };
    }
    return {
      id: createTemplateBlockId(),
      type: block.type,
      config: sanitized,
    };
  });
  if (parsedBlocks.length === 0) {
    throw new Error(t("template.error.invalidFile"));
  }
  return parsedBlocks;
};

const isValidTemplatePayload = (payload) => {
  if (!payload || typeof payload !== "object") {
    return false;
  }
  try {
    parseTemplatePayload(payload);
    return true;
  } catch {
    return false;
  }
};

// Generic yes/no confirm backed by the template-generic-confirm modal. Resolves
// true on Yes, false on No/dismiss. Falls back to window.confirm when the modal
// isn't present (e.g. tests).
let genericConfirmResolve = null;

const openGenericConfirm = (title, message) => {
  if (!templateGenericConfirmOverlay) {
    return Promise.resolve(window.confirm(message));
  }
  if (templateGenericConfirmTitle) {
    templateGenericConfirmTitle.textContent = title || "";
  }
  if (templateGenericConfirmMessage) {
    templateGenericConfirmMessage.textContent = message || "";
  }
  if (genericConfirmResolve) {
    genericConfirmResolve(false);
    genericConfirmResolve = null;
  }
  templateGenericConfirmOverlay.classList.add("active");
  // Default to "No": a stray Enter/Space (the trigger button may still hold
  // focus) must never confirm a destructive action.
  templateGenericConfirmNo?.focus();
  return new Promise((resolve) => {
    genericConfirmResolve = resolve;
  });
};

const closeGenericConfirm = (result) => {
  templateGenericConfirmOverlay?.classList.remove("active");
  if (genericConfirmResolve) {
    genericConfirmResolve(result);
    genericConfirmResolve = null;
  }
};

// Persists the current scratchpad blocks as a named profile via the backend,
// then refreshes the library and selects the saved profile for editing.
const persistProfile = async (name) => {
  if (!tauriInvoke) {
    setTemplateStatus(t("template.error.saveFailed", { error: "backend unavailable" }));
    return false;
  }
  try {
    const savedName = await tauriInvoke("save_profile", {
      name,
      templatePayload: serializeTemplate(),
    });
    await refreshProfileLibrary();
    const canonical = typeof savedName === "string" && savedName ? savedName : name;
    templateState.editorProfileName = canonical;
    templateState.dirty = false;
    syncUnsavedNotice();
    // Newly saved profiles are auto-selected for generation.
    if (!settingsState.selectedProfiles.includes(canonical)) {
      settingsState.selectedProfiles.push(canonical);
      saveSettings();
    }
    renderProfileOptions();
    updateProfileSummary();
    setTemplateStatus(t("template.status.saved"));
    return true;
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    setTemplateStatus(t("template.error.saveFailed", { error: message }));
    return false;
  }
};

// Opens the save-profile modal, pre-filling the current editor profile name
// (unless it's a built-in, which can't be overwritten).
const openSaveProfileModal = () => {
  if (!templateSaveOverlay || !templateSaveNameInput) {
    return;
  }
  const current = templateState.editorProfileName || "";
  templateSaveNameInput.value = isBuiltinProfileName(current) ? "" : current;
  if (templateSaveError) {
    templateSaveError.textContent = "";
  }
  templateSaveOverlay.classList.add("active");
  templateSaveNameInput.focus();
  templateSaveNameInput.select();
};

const closeSaveProfileModal = () => {
  templateSaveOverlay?.classList.remove("active");
};

// Validates the entered name and saves (prompting to overwrite when a custom
// profile of the same name exists). Reserved built-in names are rejected.
const confirmSaveProfile = async () => {
  const name = (templateSaveNameInput?.value || "").trim();
  if (!name) {
    if (templateSaveError) {
      templateSaveError.textContent = t("template.save.errorEmpty");
    }
    return;
  }
  // Different names can end up as the same file ("My Crew!" and "My_Crew")
  const savedName = sanitizeProfileFilename(name);
  if (isBuiltinProfileName(savedName)) {
    if (templateSaveError) {
      templateSaveError.textContent = t("template.save.errorReserved");
    }
    return;
  }
  if (findProfile(savedName)) {
    const overwrite = await openGenericConfirm(
      t("template.overwrite.title"),
      t("template.overwrite.message", { name: savedName })
    );
    if (!overwrite) {
      return;
    }
  }
  const ok = await persistProfile(name);
  if (ok) {
    closeSaveProfileModal();
  }
};

// Deletes a saved profile after confirmation. Built-ins cannot be deleted.
const deleteProfile = async (name) => {
  if (isBuiltinProfileName(name) || !tauriInvoke) {
    return;
  }
  const confirmed = await openGenericConfirm(
    t("template.delete.title"),
    t("template.delete.message", { name })
  );
  if (!confirmed) {
    return;
  }
  try {
    await tauriInvoke("delete_profile", { name });
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    setTemplateStatus(t("template.error.deleteFailed", { error: message }));
    return;
  }
  await refreshProfileLibrary();
  // If the deleted profile was loaded in the editor, fall back to standard.
  if (
    templateState.editorProfileName.toLowerCase() === name.toLowerCase()
  ) {
    templateState.dirty = false;
    loadProfileIntoEditor("standard");
  }
  renderProfileOptions();
  updateProfileSummary();
  setTemplateStatus(t("template.status.deleted"));
};

// Imports a shared profile JSON file into the library. Prompts for a name
// (defaulting to the file's base name) and saves it like any custom profile.
const importProfileFromFile = (file) => {
  const reader = new FileReader();
  reader.onload = async () => {
    let blocks;
    try {
      const payload = JSON.parse(String(reader.result || ""));
      blocks = parseTemplatePayload(payload);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      setTemplateStatus(t("template.error.loadFailed", { error: message }));
      return;
    }
    if (!(await confirmDiscardScratchpad())) {
      return;
    }
    // Load the imported blocks into the scratchpad and prompt to name/save.
    templateState.blocks = blocks;
    templateState.dirty = true;
    syncUnsavedNotice();
    renderTemplateBuilder();
    renderTemplatePreview();
    setTemplateStatus(t("template.status.imported"));
    const baseName = (file.name || "imported").replace(/\.json$/i, "");
    if (templateSaveNameInput) {
      openSaveProfileModal();
      templateSaveNameInput.value = isBuiltinProfileName(baseName) ? "" : baseName;
    }
  };
  reader.onerror = () => {
    const message =
      reader.error && reader.error.message ? reader.error.message : "unknown";
    setTemplateStatus(t("template.error.loadFailed", { error: message }));
  };
  reader.readAsText(file);
};

const openProfilesFolder = async () => {
  if (!tauriInvoke) {
    return;
  }
  try {
    await tauriInvoke("open_profiles_folder");
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    setTemplateStatus(t("template.error.openFolderFailed", { error: message }));
  }
};

const copyTemplatePreview = async () => {
  if (!templatePreviewOutput || templatePreviewOutput.classList.contains("is-error")) {
    return;
  }
  const text = templatePreviewOutput.value;
  if (!text) {
    return;
  }
  if (navigator?.clipboard?.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const textarea = document.createElement("textarea");
  textarea.value = text;
  document.body.appendChild(textarea);
  textarea.select();
  document.execCommand("copy");
  document.body.removeChild(textarea);
};

const refreshQrModalText = () => {
  if (!qrModalOutput) {
    return;
  }
  if (qrWaitingTextValues.includes(qrModalOutput.textContent)) {
    updateQrModalText(t("qr.waiting"));
  }
};

const applyTranslations = () => {
  if (document?.documentElement) {
    document.documentElement.lang = settingsState.language || "en";
  }
  document.querySelectorAll("[data-i18n]").forEach((element) => {
    const key = element.dataset.i18n;
    if (key) {
      element.textContent = t(key);
    }
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((element) => {
    const key = element.dataset.i18nPlaceholder;
    if (key) {
      element.placeholder = t(key);
    }
  });
  if (typeof updateOsSummary === "function") {
    updateOsSummary();
  }
  if (typeof updateBranchSummary === "function") {
    renderBranchOptions();
    updateBranchSummary();
  }
  refreshQrModalText();
  syncChecksumFileToggle();
  if (templateModalOverlay?.classList.contains("active")) {
    populateTemplateBlockSelect();
    renderProfileOptions();
    updateProfileSummary();
    renderTemplateBuilder();
    syncTemplatePreviewMeta();
    renderTemplatePreview();
  }
  if (outputConflictOverlay?.classList.contains("active")) {
    updateOutputConflictText();
  }
};

// Compression password found in the legacy localStorage blob, held only until
// startup migrates it into the backend store (see initCompressionPasswordStore).
let legacyCompressionPassword = "";

// Load settings from localStorage on startup
const loadSettings = () => {
  try {
    const saved = localStorage.getItem("omnipacker-settings");
    if (saved) {
      const parsed = JSON.parse(saved);
      if (typeof parsed.skipCompression === "boolean") {
        settingsState.skipCompression = parsed.skipCompression;
      }
      if (COMPRESSION_LEVELS.includes(parsed.compressionLevel)) {
        settingsState.compressionLevel = parsed.compressionLevel;
      }
      if (typeof parsed.verifyDownload === "boolean") {
        settingsState.verifyDownload = parsed.verifyDownload;
      }
      if (typeof parsed.addAppidFile === "boolean") {
        settingsState.addAppidFile = parsed.addAppidFile;
      }
      if (typeof parsed.testArchive === "boolean") {
        settingsState.testArchive = parsed.testArchive;
      }
      if (typeof parsed.createChecksumFile === "boolean") {
        settingsState.createChecksumFile = parsed.createChecksumFile;
      }
      if (typeof parsed.compressionPasswordEnabled === "boolean") {
        settingsState.compressionPasswordEnabled =
          parsed.compressionPasswordEnabled;
      }
      // Legacy migration: older builds persisted the compression password in
      // this localStorage blob. Adopt it for this session; the async store
      // init pushes it to the backend and rewrites the blob without it.
      if (
        typeof parsed.compressionPassword === "string" &&
        parsed.compressionPassword
      ) {
        legacyCompressionPassword = parsed.compressionPassword;
        settingsState.compressionPassword = parsed.compressionPassword;
      }
      if (typeof parsed.customCompressionArgs === "string") {
        settingsState.customCompressionArgs = parsed.customCompressionArgs;
      }
      if (typeof parsed.splitArchiveEnabled === "boolean") {
        settingsState.splitArchiveEnabled = parsed.splitArchiveEnabled;
      }
      if (typeof parsed.splitSizePreset === "string") {
        settingsState.splitSizePreset = parsed.splitSizePreset;
      }
      if (typeof parsed.splitCustomSize === "string") {
        settingsState.splitCustomSize = parsed.splitCustomSize;
      }
      if (parsed.splitCustomUnit === "m" || parsed.splitCustomUnit === "g") {
        settingsState.splitCustomUnit = parsed.splitCustomUnit;
      }
      if (typeof parsed.defaultQrLogin === "boolean") {
        settingsState.defaultQrLogin = parsed.defaultQrLogin;
      }
      if (typeof parsed.language === "string") {
        settingsState.language = parsed.language;
      }
      if (typeof parsed.skippedUpdateVersion === "string") {
        settingsState.skippedUpdateVersion = parsed.skippedUpdateVersion;
      }
      if (typeof parsed.uploaderName === "string") {
        settingsState.uploaderName = parsed.uploaderName;
      }
      if (typeof parsed.uploadDate === "string") {
        settingsState.uploadDate = parsed.uploadDate;
      }
      if (typeof parsed.uploadDateUseToday === "boolean") {
        settingsState.uploadDateUseToday = parsed.uploadDateUseToday;
      }
      if (
        parsed.uploadDateFormat === "long" ||
        parsed.uploadDateFormat === "iso" ||
        parsed.uploadDateFormat === "dmy" ||
        parsed.uploadDateFormat === "mdy"
      ) {
        settingsState.uploadDateFormat = parsed.uploadDateFormat;
      }
      if (
        Array.isArray(parsed.selectedProfiles) &&
        parsed.selectedProfiles.every((name) => typeof name === "string")
      ) {
        settingsState.selectedProfiles = parsed.selectedProfiles;
      }
      if (typeof parsed.outputDirEnabled === "boolean") {
        settingsState.outputDirEnabled = parsed.outputDirEnabled;
      }
      if (typeof parsed.outputDir === "string") {
        settingsState.outputDir = parsed.outputDir;
      }
    }
    // Note: the enabled-but-empty-password sanity check happens in
    // initCompressionPasswordStore, after the password has been fetched from
    // the backend store (it is no longer part of this localStorage blob).
    if (
      settingsState.splitArchiveEnabled &&
      settingsState.splitSizePreset === "custom" &&
      !resolveSplitVolumeSize()
    ) {
      settingsState.splitArchiveEnabled = false;
    }
  } catch (e) {
    console.debug("[OmniPacker] Failed to load settings:", e);
  }
};

// Keys of settingsState that persist in localStorage. Explicit allowlist so a
// new field never becomes silently persistent (and secrets never land here —
// compressionPassword lives in the portable-aware backend store instead).
const PERSISTED_SETTINGS_KEYS = [
  "skipCompression",
  "compressionLevel",
  "verifyDownload",
  "addAppidFile",
  "testArchive",
  "createChecksumFile",
  "compressionPasswordEnabled",
  "customCompressionArgs",
  "splitArchiveEnabled",
  "splitSizePreset",
  "splitCustomSize",
  "splitCustomUnit",
  "defaultQrLogin",
  "language",
  "uploaderName",
  "uploadDate",
  "uploadDateUseToday",
  "uploadDateFormat",
  "selectedProfiles",
  "skippedUpdateVersion",
  "outputDirEnabled",
  "outputDir",
];

// Save settings to localStorage
const saveSettings = () => {
  try {
    const persisted = {};
    for (const key of PERSISTED_SETTINGS_KEYS) {
      persisted[key] = settingsState[key];
    }
    localStorage.setItem("omnipacker-settings", JSON.stringify(persisted));
  } catch (e) {
    console.debug("[OmniPacker] Failed to save settings:", e);
  }
};

// The compression password is stored via the backend (portable-aware config
// dir, same scheme as saved logins) rather than localStorage. Fire-and-forget:
// a failed save only costs persistence, not the in-session value.
const persistCompressionPassword = () => {
  if (!tauriInvoke) {
    return;
  }
  tauriInvoke("save_compression_password", {
    password: settingsState.compressionPassword || "",
  }).catch((e) => {
    console.debug("[OmniPacker] Failed to save compression password:", e);
  });
};

// Loads the stored compression password on startup and migrates any value
// left in the legacy localStorage blob into the backend store (the blob is
// rewritten without it by the saveSettings allowlist).
const initCompressionPasswordStore = async () => {
  if (!tauriInvoke) {
    return;
  }
  try {
    if (legacyCompressionPassword) {
      settingsState.compressionPassword = legacyCompressionPassword;
      legacyCompressionPassword = "";
      persistCompressionPassword();
      saveSettings();
    } else {
      const stored = await tauriInvoke("load_compression_password");
      settingsState.compressionPassword = stored || "";
    }
  } catch (e) {
    console.debug("[OmniPacker] Failed to load compression password:", e);
  }
  if (
    settingsState.compressionPasswordEnabled &&
    !settingsState.compressionPassword.trim()
  ) {
    settingsState.compressionPasswordEnabled = false;
  }
  if (compressionPasswordInput) {
    compressionPasswordInput.value = settingsState.compressionPassword;
  }
  if (compressionPasswordToggle) {
    compressionPasswordToggle.checked = settingsState.compressionPasswordEnabled;
  }
  syncCompressionPasswordUI();
};

// Resolves the current split settings into a 7-Zip volume-size token like
// "100m" or "4g". Returns "" when splitting is off or the custom size is
// missing/invalid, so callers can treat empty as "no split".
const resolveSplitVolumeSize = () => {
  if (!settingsState.splitArchiveEnabled) {
    return "";
  }
  if (settingsState.splitSizePreset === "custom") {
    const value = Number(settingsState.splitCustomSize);
    if (!Number.isInteger(value) || value <= 0) {
      return "";
    }
    const unit = settingsState.splitCustomUnit === "g" ? "g" : "m";
    return `${value}${unit}`;
  }
  return settingsState.splitSizePreset;
};

// Formats a Date per one of the supported upload-date formats.
const formatUploadDate = (date, format) => {
  const year = date.getFullYear();
  const month = date.getMonth() + 1;
  const day = date.getDate();
  const pad = (n) => String(n).padStart(2, "0");
  if (format === "iso") {
    return `${year}-${pad(month)}-${pad(day)}`;
  }
  if (format === "dmy") {
    return `${pad(day)}/${pad(month)}/${year}`;
  }
  if (format === "mdy") {
    return `${pad(month)}/${pad(day)}/${year}`;
  }
  const monthNames = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];
  return `${monthNames[date.getMonth()]} ${day}, ${year}`;
};

// Resolves the {{upload_date}} value. When "use today" is on, returns today's
// date in the chosen format; otherwise the manually typed text (blank if unset).
const resolveUploadDate = () => {
  if (settingsState.uploadDateUseToday) {
    return formatUploadDate(new Date(), settingsState.uploadDateFormat);
  }
  return settingsState.uploadDate || "";
};

const syncUploadDateUI = () => {
  if (uploadDateInput) {
    uploadDateInput.disabled = settingsState.uploadDateUseToday;
  }
  if (uploadDateFormatRow) {
    uploadDateFormatRow.classList.toggle(
      "active",
      settingsState.uploadDateUseToday
    );
  }
};

// The size can be picked while splitting is off; only the checkbox turns it on.
const syncSplitArchiveUI = () => {
  splitCustomRow?.classList.toggle("active", splitSizePreset?.value === "custom");
  if (splitCustomWarning) {
    splitCustomWarning.hidden = !(
      settingsState.splitArchiveEnabled &&
      settingsState.splitSizePreset === "custom" &&
      !resolveSplitVolumeSize()
    );
  }
};

const syncCompressionPasswordUI = (shouldFocus = false) => {
  if (!compressionPasswordToggle || !compressionPasswordInput) {
    return;
  }
  const enabled = compressionPasswordToggle.checked;
  compressionPasswordInput.disabled = !enabled;
  if (enabled && shouldFocus) {
    compressionPasswordInput.focus();
  }
};

const isCompressionPasswordValid = () => {
  if (!compressionPasswordToggle?.checked) {
    return true;
  }
  return Boolean(compressionPasswordInput?.value?.trim());
};

// Enables/disables the custom-output-folder path field and Browse button to
// track its checkbox, mirroring the compression-password row.
const syncOutputDirUI = () => {
  if (!outputDirToggle) {
    return;
  }
  const enabled = outputDirToggle.checked;
  if (outputDirInput) {
    outputDirInput.disabled = !enabled;
  }
  if (outputDirBrowse) {
    outputDirBrowse.disabled = !enabled;
  }
};

const setOutputDirStatus = (message, isError = false) => {
  if (!outputDirStatus) {
    return;
  }
  outputDirStatus.textContent = message || "";
  outputDirStatus.classList.toggle("settings-hint-error", Boolean(message) && isError);
};

// Selected templates that show checksums. Mirrors profiles_use_checksums in
// template_renderer.rs, which makes the backend hash for those templates.
const getChecksumProfileNames = () =>
  resolveSelectedProfilesForGeneration()
    .filter(({ blocks }) =>
      blocks.some(
        ({ type, config }) =>
          type === "checksum_list" ||
          (type !== "depot_list" &&
            /\{\{\s*sha256\s*\}\}/.test(config.template ?? config.text ?? "")),
      ),
    )
    .map(({ name }) => profileDisplayName(name));

// Shows what the next job will really do: a selected template that uses
// checksums turns the file on by itself, so the checkbox is locked on and says
// why. The user's own choice in settingsState is left alone.
const syncChecksumFileToggle = () => {
  if (!checksumFileToggle) {
    return;
  }
  // Nothing is hashed without an archive.
  const names = settingsState.skipCompression ? [] : getChecksumProfileNames();
  const forced = names.length > 0;
  checksumFileToggle.checked = forced || settingsState.createChecksumFile;
  checksumFileToggle.disabled = forced;
  checksumFileToggle
    .closest(".settings-checkbox-row")
    ?.classList.toggle("is-locked", forced);
  if (checksumFileForcedNote) {
    checksumFileForcedNote.hidden = !forced;
    checksumFileForcedNote.textContent = forced
      ? t(
          names.length === 1
            ? "settings.checksumFileForced"
            : "settings.checksumFileForcedMany",
          { names: names.join(", ") },
        )
      : "";
  }
};

// Apply settings to UI
const applySettingsToUI = () => {
  if (skipCompressionToggle) {
    skipCompressionToggle.checked = settingsState.skipCompression;
  }
  if (compressionLevelSelect) {
    compressionLevelSelect.value = settingsState.compressionLevel;
  }
  if (verifyDownloadToggle) {
    verifyDownloadToggle.checked = settingsState.verifyDownload;
  }
  if (appidFileToggle) {
    appidFileToggle.checked = settingsState.addAppidFile;
  }
  if (testArchiveToggle) {
    testArchiveToggle.checked = settingsState.testArchive;
  }
  if (outputDirToggle) {
    outputDirToggle.checked = settingsState.outputDirEnabled;
  }
  if (outputDirInput) {
    outputDirInput.value = settingsState.outputDir || "";
  }
  if (compressionPasswordToggle) {
    compressionPasswordToggle.checked = settingsState.compressionPasswordEnabled;
  }
  if (compressionPasswordInput) {
    compressionPasswordInput.value = settingsState.compressionPassword;
  }
  if (customCompressionArgsInput) {
    customCompressionArgsInput.value = settingsState.customCompressionArgs;
  }
  if (splitArchiveToggle) {
    splitArchiveToggle.checked = settingsState.splitArchiveEnabled;
  }
  if (splitSizePreset) {
    splitSizePreset.value = settingsState.splitSizePreset;
  }
  if (splitCustomSize) {
    splitCustomSize.value = settingsState.splitCustomSize;
  }
  if (splitCustomUnit) {
    splitCustomUnit.value = settingsState.splitCustomUnit;
  }
  if (defaultQrToggle) {
    defaultQrToggle.checked = settingsState.defaultQrLogin;
  }
  if (languageSelect) {
    languageSelect.value = settingsState.language;
  }
  if (uploaderNameInput) {
    uploaderNameInput.value = settingsState.uploaderName || "";
  }
  if (uploadDateInput) {
    uploadDateInput.value = settingsState.uploadDate || "";
  }
  if (uploadDateTodayToggle) {
    uploadDateTodayToggle.checked = settingsState.uploadDateUseToday;
  }
  if (uploadDateFormatSelect) {
    uploadDateFormatSelect.value = settingsState.uploadDateFormat;
  }
  syncCompressionPasswordUI();
  syncOutputDirUI();
  syncSplitArchiveUI();
  syncUploadDateUI();
  applyTranslations();
};

const applyDefaultQrLogin = () => {
  if (!qrLoginToggle) {
    return;
  }
  qrLoginToggle.checked = Boolean(settingsState.defaultQrLogin);
  const credentialsPanel = qrLoginToggle.closest(".credentials");
  credentialsPanel?.classList.toggle("qr-enabled", qrLoginToggle.checked);
  renderAll();
};

let jobSequence = 0;

const createJobId = () => {
  if (typeof crypto !== "undefined" && crypto.randomUUID) {
    return crypto.randomUUID();
  }
  jobSequence += 1;
  return `job-${Date.now()}-${jobSequence}`;
};

// Shared credentials + appId for a queueing action. OS and branch are resolved
// separately (see getSelectedOsValues / getSelectedBranches) so one click can
// fan out into the cartesian product of checked OS × checked branches.
const getCredentialSnapshot = () => ({
  appId: appIdInput?.value?.trim() || "unknown",
  language: gameLanguageSelect?.value || "english",
  username: steamUsernameInput?.value?.trim() || "",
  password: steamPasswordInput?.value || "",
  qrEnabled: Boolean(qrLoginToggle?.checked),
});

const syncAuthFromForm = (job) => {
  if (!job) {
    return;
  }
  job.username = steamUsernameInput?.value?.trim() || "";
  job.password = steamPasswordInput?.value || "";
  job.qrEnabled = Boolean(qrLoginToggle?.checked);
  job.rememberPassword = false;
};

const extractRememberedUsername = (line) => {
  if (!line) {
    return null;
  }
  const match = line.match(/-username\s+(\S+)/);
  return match ? match[1] : null;
};

const rememberQrLogin = (job, line) => {
  if (!job?.qrEnabled) {
    return;
  }
  const username = extractRememberedUsername(line);
  if (!username) {
    return;
  }
  authState.rememberedUsername = username;

  // Update current job so subsequent operations can reuse credentials
  job.username = username;
  job.rememberPassword = true;
};

const applyRememberedAuth = (job) => {
  if (!job) {
    return;
  }
  if (job.qrEnabled && authState.rememberedUsername) {
    job.qrEnabled = false;
    job.username = authState.rememberedUsername;
    job.password = "";
    job.rememberPassword = true;
    pushJobLog(job, t("auth.reuseQr", { username: authState.rememberedUsername }));
  }
};

const setSavedLogin = (login) => {
  authState.savedLogin = login;
  if (steamUsernameInput) {
    steamUsernameInput.value = login?.username ?? "";
  }
  if (steamPasswordInput) {
    steamPasswordInput.value = login?.password ?? "";
  }
};

const hasSavedLogin = () => Boolean(authState.savedLogin);

// When the user has not saved their login, wipe DepotDownloader's stored token
// once a queue run ends. DD's -clear-token only rides on the final queued job
// and only fires after a successful download, so a cancelled or failed queue
// would otherwise leave a reusable token on disk.
const clearStoredTokenIfUnsaved = () => {
  if (hasSavedLogin() || !tauriInvoke) {
    return;
  }
  void tauriInvoke("clear_dd_login_token").catch((error) => {
    console.debug("[OmniPacker] Failed to clear stored login token:", error);
  });
};

const createJob = ({
  appId,
  os,
  language,
  depotSelection,
  buildIdOverride,
  branch,
  branchPassword,
  username,
  password,
  qrEnabled,
}) => {
  const job = {
    id: createJobId(),
    appId,
    os,
    // Steam language code for language-specific depots; "english" is the default.
    language: language || "english",
    // Advanced selection: [{ depotId, manifestId }] (empty = automatic), plus
    // an optional typed build number for pinned manifests.
    depotSelection: depotSelection || [],
    buildIdOverride: buildIdOverride || "",
    branch,
    branchPassword: branchPassword || "",
    username,
    password,
    qrEnabled,
    rememberPassword: false,
    status: "queued",
    logs: [],
    compressionProgress: null,
    hashProgress: null,
    verifyProgress: null,
    // Whole-job download progress from dd:progress. null until the first event.
    downloadProgress: null, // { jobPercent, completedDepots, totalDepots, depotPercent }
    // Snapshot of whether this job will compress, taken at start time so the
    // total progress bar weighting is stable even if the global setting changes.
    willCompress: true,
    qrText: null,
    qrCaptureActive: false,
    qrCaptureLines: [],
    steamGuardEmailPending: false,
    // Set by dd:build_mismatch when Steam served an older build than the
    // branch's current one: { downloadedBuild, latestBuild }.
    buildMismatch: null,
    // Set by dd:failed_links: number of symbolic links that could not be created.
    failedLinks: 0,
    // Set by dd:compression_summary when the archive is done:
    // { level, elapsedSecs, sourceBytes, archiveBytes }.
    compressionSummary: null,
    backendJobId: null, // Job ID assigned by backend (staging directory name)
    stagingDir: null, // Staging directory path
  };
  jobState.jobs.set(job.id, job);
  jobState.order.push(job.id);
  return job;
};

const getRunningJob = () =>
  jobState.runningJobId
    ? jobState.jobs.get(jobState.runningJobId) || null
    : null;

const getSelectedJob = () =>
  jobState.selectedJobId
    ? jobState.jobs.get(jobState.selectedJobId) || null
    : null;

const getJobByBackendId = (backendJobId) => {
  if (!backendJobId) {
    return null;
  }
  for (const job of jobState.jobs.values()) {
    if (job.backendJobId === backendJobId) {
      return job;
    }
  }
  return null;
};

const resolveEventJob = (payload) => {
  const backendJobId = payload?.jobId;
  if (backendJobId) {
    const matchingJob = getJobByBackendId(backendJobId);
    if (matchingJob) {
      return matchingJob;
    }
    // Startup race: the backend emits the first events carrying the real
    // job_id before run_depotdownloader has returned it to the frontend, so
    // the running job may not have its backendJobId set yet. Bind it here.
    const runningJob = getRunningJob();
    if (runningJob && !runningJob.backendJobId) {
      runningJob.backendJobId = backendJobId;
      return runningJob;
    }
    // A jobId that matches no job while the running job is already identified
    // is a stale/stray event. Orphan it instead of misattributing it to the
    // current job (which would pollute its log or drive a bogus transition).
    return null;
  }
  // jobId-less events still attach to the running job.
  return getRunningJob();
};

const getNextQueuedJob = () => {
  for (const jobId of jobState.order) {
    const job = jobState.jobs.get(jobId);
    if (job?.status === "queued") {
      return job;
    }
  }
  return null;
};

const hasQueuedJobs = () =>
  jobState.order.some((jobId) => jobState.jobs.get(jobId)?.status === "queued");

// True when `job` is the only job still queued, i.e. the final job of the
// current queue run. Used to decide when DepotDownloader should wipe its stored
// login token (see clearToken in buildJobMetadata).
const isLastQueuedJob = (job) =>
  !jobState.order.some((jobId) => {
    const other = jobState.jobs.get(jobId);
    return other && other !== job && other.status === "queued";
  });

const isRunningJob = (jobId) => jobState.runningJobId === jobId;
const isQueueRunning = () => Boolean(jobState.runningJobId);

// Adding requires at least one OS and one branch checked, since one click fans
// out into the cartesian product of the two. Also blocked while a job runs.
const syncAddToQueueButton = () => {
  if (!addToQueueButton) {
    return;
  }
  const hasSelection =
    getSelectedOsValues().length > 0 && getSelectedBranches().length > 0;
  addToQueueButton.disabled = isQueueRunning() || !hasSelection;
};

const updateFormInputState = () => {
  const running = isQueueRunning();
  const qrEnabled = Boolean(qrLoginToggle?.checked);
  const loginLocked = hasSavedLogin();

  // Disable form inputs
  if (appIdInput) appIdInput.disabled = running;
  if (gameLanguageSelect) gameLanguageSelect.disabled = running;
  if (advancedDepotsButton) advancedDepotsButton.disabled = running;
  setDropdownDisabled(osDropdown, running);
  setDropdownDisabled(branchDropdown, running);
  syncAddToQueueButton();

  // Disable credentials (QR or saved login lock)
  if (steamUsernameInput) {
    steamUsernameInput.disabled = running || qrEnabled || loginLocked;
  }
  if (steamPasswordInput) {
    steamPasswordInput.disabled = running || qrEnabled || loginLocked;
  }

  // Visual feedback
  const gameManager = document.querySelector(".game-manager");
  const branchManager = document.querySelector('[aria-label="Branch Manager"]');
  const credentials = document.querySelector(".credentials");

  if (gameManager) gameManager.classList.toggle("form-inputs-disabled", running);
  if (branchManager) branchManager.classList.toggle("form-inputs-disabled", running);
  if (credentials) credentials.classList.toggle("form-inputs-disabled", running);
};

const moveJob = (jobId, direction) => {
  if (isQueueRunning()) {
    return;
  }
  if (isRunningJob(jobId)) {
    return;
  }
  const index = jobState.order.indexOf(jobId);
  if (index === -1) {
    return;
  }
  const nextIndex = index + direction;
  if (nextIndex < 0 || nextIndex >= jobState.order.length) {
    return;
  }
  const order = jobState.order;
  [order[index], order[nextIndex]] = [order[nextIndex], order[index]];
};

const removeJob = (jobId) => {
  if (isQueueRunning()) {
    return;
  }
  if (isRunningJob(jobId)) {
    return;
  }
  const index = jobState.order.indexOf(jobId);
  if (index === -1) {
    return;
  }
  jobState.order.splice(index, 1);
  jobState.jobs.delete(jobId);

  if (jobState.selectedJobId === jobId) {
    if (jobState.order.length === 0) {
      jobState.selectedJobId = null;
      return;
    }
    const nextIndex = Math.min(index, jobState.order.length - 1);
    jobState.selectedJobId = jobState.order[nextIndex] ?? null;
  }
};

// Puts a cancelled or failed job back in line with the same settings. Login
// details are read from the form again when it starts.
const retryJob = (jobId) => {
  if (isQueueRunning()) {
    return;
  }
  const job = jobState.jobs.get(jobId);
  if (job?.status !== "cancelled" && job?.status !== "failed") {
    return;
  }
  resetJobForRetry(job);
  jobState.selectedJobId = jobId;
};

const clearQueuedJobs = () => {
  if (isQueueRunning()) {
    alert(t("alert.clearQueue"));
    return;
  }

  if (jobState.order.length === 0) {
    return;
  }

  // Clear all jobs
  jobState.jobs.clear();
  jobState.order = [];
  jobState.selectedJobId = null;
};

const trimJobLogs = (job) => {
  if (job.logs.length <= LOG_LINE_CAP + LOG_TRIM_MARGIN) {
    return false;
  }
  const trimCount = job.logs.length - LOG_LINE_CAP;
  job.logs.splice(0, trimCount);
  return true;
};

const scheduleConsoleRender = () => {
  if (!consoleOutput || activeTab !== "console") {
    return;
  }
  if (consoleRenderState.timer) {
    return;
  }
  consoleRenderState.timer = window.setTimeout(() => {
    consoleRenderState.timer = null;
    renderConsole();
  }, CONSOLE_FLUSH_INTERVAL_MS);
};

const debugConsoleLog = (message) => {
  if (!tauriInvoke) {
    return;
  }
  void tauriInvoke("debug_console_log", { line: message }).catch(() => {});
};

const pushJobLog = (job, message, options = {}) => {
  if (!job) {
    return;
  }
  const { forwardToDebug = true } = options;
  job.logs.push(message);
  const trimmed = trimJobLogs(job);
  if (forwardToDebug) {
    debugConsoleLog(message);
  }
  if (job.id === jobState.selectedJobId) {
    if (trimmed) {
      consoleRenderState.needsFullRender = true;
    }
    scheduleConsoleRender();
  }
};

const appendLogToJob = (job, payload) => {
  const line = payload?.line ?? "";
  const stream = payload?.stream ? `[${payload.stream}] ` : "";
  pushJobLog(job, `${stream}${line}`, { forwardToDebug: false });
};

const appendSystemMessage = (message) => {
  const selectedJob = getSelectedJob();
  if (selectedJob) {
    pushJobLog(selectedJob, message);
    renderAll();
    return;
  }
  if (consoleOutput) {
    consoleOutput.value = message;
    debugConsoleLog(message);
    return;
  }
  debugConsoleLog(message);
  console.debug(`[OmniPacker] ${message}`);
};

const updateQrModalText = (text) => {
  if (!qrModalOutput) {
    return;
  }
  qrModalOutput.textContent = text;
};

const openQrModal = () => {
  qrModalOverlay?.classList.add("active");
};

const closeQrModal = () => {
  qrModalOverlay?.classList.remove("active");
};

let appVersionLoaded = false;
const loadAppVersion = async () => {
  if (appVersionLoaded || !settingsVersionLabel || !tauriInvoke) {
    return;
  }
  try {
    const version = await tauriInvoke("get_app_version");
    settingsVersionLabel.textContent = version ? `v${version}` : "";
    appVersionLoaded = true;
  } catch {
    settingsVersionLabel.textContent = "";
  }
};

// Reconciles the output-dir UI with the backend's persisted value, which is the
// source of truth (an OS path the backend validates). Falls back to the
// localStorage mirror if the backend is unavailable.
const refreshOutputDirFromBackend = async () => {
  if (!tauriInvoke) {
    return;
  }
  try {
    const saved = await tauriInvoke("get_output_override");
    // With no override the path is only remembered, for turning it back on.
    if (saved) {
      settingsState.outputDir = saved;
    }
    settingsState.outputDirEnabled = Boolean(saved);
    saveSettings();
    if (outputDirToggle) {
      outputDirToggle.checked = settingsState.outputDirEnabled;
    }
    if (outputDirInput) {
      outputDirInput.value = settingsState.outputDir;
    }
    syncOutputDirUI();
    setOutputDirStatus("");
  } catch {
    // Keep the localStorage-mirrored values already applied by applySettingsToUI.
  }
};

const setActiveSettingsTab = (name) => {
  settingsTabs.forEach((tab) => {
    const isActive = tab.dataset.settingsTab === name;
    tab.classList.toggle("active", isActive);
    tab.setAttribute("aria-selected", String(isActive));
  });
  settingsPanels.forEach((panel) => {
    panel.classList.toggle("active", panel.id === `settings-panel-${name}`);
  });
};

settingsTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    setActiveSettingsTab(tab.dataset.settingsTab);
  });
});

const openSettingsModal = () => {
  applySettingsToUI();
  void loadAppVersion();
  void refreshOutputDirFromBackend();
  settingsModalOverlay?.classList.add("active");
};

const closeSettingsModal = () => {
  if (!isCompressionPasswordValid()) {
    window.alert(t("settings.compressionPasswordRequired"));
    setActiveSettingsTab("compression");
    compressionPasswordInput?.focus();
    return;
  }
  settingsModalOverlay?.classList.remove("active");
};

const openSteamGuardModal = () => {
  steamGuardModalOverlay?.classList.add("active");
};

const closeSteamGuardModal = () => {
  steamGuardModalOverlay?.classList.remove("active");
};

const setSteamGuardEmailBusy = (busy) => {
  steamGuardEmailState.busy = busy;
  if (steamGuardEmailInput) {
    steamGuardEmailInput.disabled = busy;
  }
  if (steamGuardEmailSubmitButton) {
    steamGuardEmailSubmitButton.disabled = busy;
  }
};

const steamGuardCodeKey = (name) =>
  `steamGuard.${steamGuardEmailState.kind}.${name}`;

const updateSteamGuardEmailMessage = (line) => {
  if (!steamGuardEmailMessage) {
    return;
  }
  const provider = extractSteamGuardEmailProvider(line);
  steamGuardEmailState.provider = provider;
  steamGuardEmailMessage.textContent =
    steamGuardEmailState.kind === "email" && !provider
      ? t("steamGuard.email.messageNoProvider")
      : t(steamGuardCodeKey("message"), { provider });
};

const openSteamGuardEmailModal = (kind, line, jobId) => {
  steamGuardEmailState.kind = kind;
  steamGuardEmailState.jobId = jobId || null;
  if (steamGuardCodeTitle) {
    steamGuardCodeTitle.dataset.i18n = steamGuardCodeKey("title");
    steamGuardCodeTitle.textContent = t(steamGuardCodeKey("title"));
  }
  if (steamGuardCodeIcon) {
    steamGuardCodeIcon.textContent = kind === "app" ? "\u{1F512}" : "\u{1F4E7}";
  }
  setSteamGuardEmailBusy(false);
  updateSteamGuardEmailMessage(line);
  if (steamGuardEmailInput) {
    steamGuardEmailInput.value = "";
  }
  if (steamGuardEmailStatus) {
    steamGuardEmailStatus.textContent = t(steamGuardCodeKey("status"));
  }
  steamGuardEmailOverlay?.classList.add("active");
  steamGuardEmailInput?.focus();
};

const closeSteamGuardEmailModal = () => {
  const job = steamGuardEmailState.jobId
    ? jobState.jobs.get(steamGuardEmailState.jobId)
    : null;
  if (job) {
    job.steamGuardEmailPending = false;
  }
  steamGuardEmailOverlay?.classList.remove("active");
  setSteamGuardEmailBusy(false);
  steamGuardEmailState.jobId = null;
  steamGuardEmailState.provider = "";
  if (steamGuardEmailInput) {
    steamGuardEmailInput.value = "";
  }
};

const resetJobForRetry = (job) => {
  if (!job) {
    return;
  }
  job.status = "queued";
  job.backendJobId = null;
  job.stagingDir = null;
  job.compressionProgress = null;
  job.hashProgress = null;
  job.verifyProgress = null;
  job.downloadProgress = null;
  job.qrText = null;
  job.qrCaptureActive = false;
  job.qrCaptureLines = [];
  job.steamGuardPending = false;
  job.steamGuardEmailPending = false;
  job.buildMismatch = null;
  job.failedLinks = 0;
  job.compressionSummary = null;
};

const requestSteamGuardEmailRetry = (job) => {
  if (!job || steamGuardEmailRetryState.requested) {
    return;
  }
  steamGuardEmailRetryState.requested = true;
  steamGuardEmailRetryState.jobId = job.id;
  job.steamGuardEmailPending = false;
  pushJobLog(job, t(steamGuardCodeKey("incorrect")));
  closeSteamGuardEmailModal();
  renderAll();

  if (!tauriInvoke) {
    pushJobLog(job, t("auth.tauriUnavailable"));
    steamGuardEmailRetryState.requested = false;
    steamGuardEmailRetryState.jobId = null;
    return;
  }

  void tauriInvoke("cancel_depotdownloader").catch((error) => {
    pushJobLog(job, t("job.cancelFailed", { error }));
    steamGuardEmailRetryState.requested = false;
    steamGuardEmailRetryState.jobId = null;
    renderAll();
  });
};

const submitSteamGuardEmailCode = async () => {
  const code = steamGuardEmailInput?.value?.trim() ?? "";
  if (!code) {
    if (steamGuardEmailStatus) {
      steamGuardEmailStatus.textContent = t(steamGuardCodeKey("empty"));
    }
    return;
  }

  if (!tauriInvoke) {
    if (steamGuardEmailStatus) {
      steamGuardEmailStatus.textContent = t("auth.tauriUnavailable");
    }
    return;
  }

  const job = steamGuardEmailState.jobId
    ? jobState.jobs.get(steamGuardEmailState.jobId)
    : getRunningJob();

  try {
    setSteamGuardEmailBusy(true);
    await tauriInvoke("submit_steam_guard_code", { code });
    if (job) {
      pushJobLog(job, t(steamGuardCodeKey("sent")));
      job.steamGuardEmailPending = false;
    }
    closeSteamGuardEmailModal();
  } catch (error) {
    if (job) {
      pushJobLog(job, t(steamGuardCodeKey("failed"), { error }));
    }
    if (steamGuardEmailStatus) {
      steamGuardEmailStatus.textContent = t(steamGuardCodeKey("failed"), { error });
    }
    setSteamGuardEmailBusy(false);
  }
};

const updateOutputConflictText = () => {
  if (!outputConflictMessage || !outputConflictPath) {
    return;
  }
  const name =
    outputConflictState.outputName ||
    outputConflictState.outputPath ||
    t("output.conflict.title");
  outputConflictMessage.textContent = t("output.conflict.message", { name });
  outputConflictPath.textContent = t("output.conflict.path", {
    path: outputConflictState.outputPath,
  });
};

const setOutputConflictBusy = (busy) => {
  outputConflictState.busy = busy;
  if (outputConflictOverwriteButton) {
    outputConflictOverwriteButton.disabled = busy;
  }
  if (outputConflictCopyButton) {
    outputConflictCopyButton.disabled = busy;
  }
  if (outputConflictCancelButton) {
    outputConflictCancelButton.disabled = busy;
  }
};

const openOutputConflictModal = (payload) => {
  outputConflictState.jobId = payload?.jobId ?? null;
  outputConflictState.outputName = payload?.outputName ?? "";
  outputConflictState.outputPath = payload?.outputPath ?? "";
  setOutputConflictBusy(false);
  updateOutputConflictText();
  outputConflictOverlay?.classList.add("active");
};

const closeOutputConflictModal = () => {
  outputConflictOverlay?.classList.remove("active");
  setOutputConflictBusy(false);
  outputConflictState.jobId = null;
  outputConflictState.outputName = "";
  outputConflictState.outputPath = "";
};

const sendOutputConflictChoice = async (choice) => {
  const jobId = outputConflictState.jobId;
  if (!jobId) {
    closeOutputConflictModal();
    return;
  }

  const job = getJobByBackendId(jobId) || getRunningJob();

  if (!tauriInvoke) {
    if (job) {
      pushJobLog(
        job,
        t("output.conflict.resolveError", {
          error: t("auth.tauriUnavailable"),
        }),
      );
      renderAll();
    }
    closeOutputConflictModal();
    return;
  }

  try {
    setOutputConflictBusy(true);
    await tauriInvoke("resolve_output_conflict", { jobId, choice });
    if (job) {
      pushJobLog(job, t(`output.conflict.choice.${choice}`));
      renderAll();
    }
  } catch (error) {
    if (job) {
      pushJobLog(job, t("output.conflict.resolveError", { error }));
      renderAll();
    }
  }

  closeOutputConflictModal();
};

// Detects Steam Guard mobile app confirmation prompt
const steamGuardPromptMatches = (line) => {
  return line.includes("STEAM GUARD!") && line.includes("Steam Mobile App");
};

// Which Steam Guard code a line asks for, if any. Mirrors CODE_PROMPTS in
// depot_runner.rs.
const steamGuardCodePromptKind = (line) => {
  const lower = line.toLowerCase();
  if (lower.includes("auth code from your authenticator app")) {
    return "app";
  }
  if (
    lower.includes("auth code sent to the email at") ||
    lower.includes("authentication code sent to your email address")
  ) {
    return "email";
  }
  return null;
};

const steamGuardEmailFailureMatches = (line) =>
  line.includes("No code was provided by the authenticator");

const steamGuardEmailInvalidCodeMatches = (line) => {
  const lower = line.toLowerCase();
  return lower.includes(
    "previous 2-factor auth code you have provided is incorrect",
  );
};

const extractSteamGuardEmailProvider = (line) => {
  const match = line.match(/email at ([^:]+):?/i);
  return match ? match[1].trim() : "";
};

// Detects successful login confirmation after Steam Guard
const steamGuardConfirmedMatches = (line) => {
  return line.trim() === "Done!" || line.includes("[stdout]  Done!");
};

const qrStartMatches = (line) => {
  const lower = line.toLowerCase();
  return lower.includes("steam mobile app") && lower.includes("qr code");
};

const isQrArtLine = (line) => {
  if (!line) {
    return false;
  }
  if (/[█▀▄]/.test(line)) {
    return true;
  }
  return /^[\s]+$/.test(line) && line.length >= 10;
};

const updateQrCapture = (job, payload) => {
  if (!job.qrEnabled || payload?.stream !== "stdout") {
    return;
  }
  const line = payload?.line ?? "";

  if (!job.qrCaptureActive && qrStartMatches(line)) {
    job.qrCaptureActive = true;
    job.qrCaptureLines = [];
    openQrModal();
    updateQrModalText(t("qr.waiting"));
    return;
  }

  if (!job.qrCaptureActive) {
    return;
  }

  if (isQrArtLine(line)) {
    job.qrCaptureLines.push(line);
    const trimmed = [...job.qrCaptureLines];
    while (trimmed.length && trimmed[0].trim() === "") {
      trimmed.shift();
    }
    while (trimmed.length && trimmed[trimmed.length - 1].trim() === "") {
      trimmed.pop();
    }
    job.qrText = trimmed.join("\n");
    updateQrModalText(job.qrText);
    return;
  }

  if (job.qrCaptureLines.length > 0) {
    job.qrCaptureActive = false;
  }
};

const qrLoginSuccessMatches = (line) =>
  line.includes("Success! Next time you can login with -username");

const mapStatusToJobState = (payload) => {
  if (!payload?.status) {
    return null;
  }
  switch (payload.status) {
    case "starting":
      return "running";
    case "resolving_metadata":
      return "running"; // Metadata resolution is part of the running phase
    case "running":
      return "running";
    case "finalizing":
      return "running";
    case "verifying":
      return "verifying";
    case "compressing":
      return "compressing";
    case "testing":
      return "testing";
    case "hashing":
      return "hashing";
    case "completed":
      return "done";
    case "cancelled":
      return "cancelled";
    case "finalization_failed":
      return "failed";
    case "error":
      return "failed";
    case "exited":
      return payload?.code === 0 ? "done" : "failed";
    default:
      return null;
  }
};

const setCompressionProgress = (job, percent) => {
  if (!Number.isFinite(percent) || percent < 0 || percent > 100) {
    return;
  }
  if (job.compressionProgress !== percent) {
    job.compressionProgress = percent;
    if (job.status === "compressing" || job.status === "testing") {
      updateProgressBars(job);
    }
  }
};

const setDownloadProgress = (job, payload) => {
  const jobPercent = Number(payload?.jobPercent);
  if (!Number.isFinite(jobPercent) || jobPercent < 0 || jobPercent > 100) {
    return;
  }
  const next = {
    jobPercent,
    completedDepots: Number(payload?.completedDepots) || 0,
    totalDepots: Number(payload?.totalDepots) || 0,
    depotPercent: Number(payload?.depotPercent) || 0,
  };
  const prev = job.downloadProgress;
  job.downloadProgress = next;
  if (job.status !== "running") {
    return;
  }
  if (
    !prev ||
    prev.completedDepots !== next.completedDepots ||
    prev.totalDepots !== next.totalDepots
  ) {
    renderQueue();
  } else if (
    prev.jobPercent !== next.jobPercent ||
    prev.depotPercent !== next.depotPercent
  ) {
    updateProgressBars(job);
  }
};

// The bars shown for a job: the whole job, then its current step. Empty when
// there is nothing to show.
const getProgressBars = (job) => {
  const total = getJobTotalProgress(job);
  if (total === null) {
    return [];
  }
  const totalBar = { name: t("queue.progressTotal"), percent: total };
  const stepName = formatStatus(job.status);
  switch (job.status) {
    case "running": {
      const dp = job.downloadProgress;
      if (dp.totalDepots > 1) {
        const name = t("queue.progressDepot", {
          current: Math.min(dp.completedDepots + 1, dp.totalDepots),
          total: dp.totalDepots,
        });
        return [totalBar, { name, percent: dp.depotPercent }];
      }
      // One depot and no compression: the step is the whole job.
      return job.willCompress
        ? [totalBar, { name: t("queue.status.downloading"), percent: dp.jobPercent }]
        : [totalBar];
    }
    case "verifying":
      return [totalBar, { name: stepName, percent: job.verifyProgress ?? 0 }];
    case "compressing":
    case "testing":
      return [totalBar, { name: stepName, percent: job.compressionProgress ?? 0 }];
    case "hashing":
      return [totalBar, { name: stepName, percent: job.hashProgress ?? 0 }];
    default:
      return [];
  }
};

// Updates the job's bars in place. Percents change several times a second, and
// rebuilding the queue that often would swallow clicks on it.
const updateProgressBars = (job) => {
  const row = queueList?.querySelector(`[data-job-id="${job.id}"]`);
  const fills = row?.querySelectorAll(".queue-item-progress-fill") ?? [];
  const labels = row?.querySelectorAll(".queue-item-progress-percent") ?? [];
  const bars = getProgressBars(job);
  if (fills.length !== bars.length) {
    renderQueue();
    return;
  }
  bars.forEach(({ percent }, i) => {
    labels[i].textContent = `${percent}%`;
    fills[i].style.width = `${percent}%`;
  });
};

// Whole-job progress (0-100) spanning both phases. When the job compresses,
// download fills the first half and compression the second half; otherwise the
// download percent is the entire bar. It never shows 100 before the job is done,
// so it waits at 99 for the steps that come last. Returns null when nothing is
// known yet.
const getJobTotalProgress = (job) => {
  const downloadPercent = Number.isFinite(job.downloadProgress?.jobPercent)
    ? job.downloadProgress.jobPercent
    : null;
  const compressionPercent = Number.isFinite(job.compressionProgress)
    ? job.compressionProgress
    : null;

  if (!job.willCompress) {
    return downloadPercent === null ? null : Math.min(99, downloadPercent);
  }

  if (job.status === "compressing") {
    return Math.min(99, Math.round(50 + (compressionPercent ?? 0) / 2));
  }
  if (job.status === "testing" || job.status === "hashing") {
    return 99;
  }
  if (downloadPercent === null) {
    return null;
  }
  return Math.round(downloadPercent / 2);
};

const setActiveTab = (name) => {
  activeTab = name;
  tabs.forEach((tab) => {
    tab.classList.toggle("active", tab.dataset.tab === name);
  });
  panels.forEach((panel) => {
    panel.classList.toggle("active", panel.id === `tab-${name}`);
  });
  if (name === "console") {
    consoleRenderState.needsFullRender = true;
    renderConsole(true);
  }
};

tabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    setActiveTab(tab.dataset.tab);
  });
});

// ── Custom checkbox dropdowns (OS + Branch) ───────────────────────────────
// Both the OS panel and the Branch panel are framework-free dropdowns: a button
// shows a summary of the current selection and opens a panel of checkboxes.
// "Add to Queue" then fans out across the cartesian product of the checked OS
// arches and the checked branches (see addJobToQueue).

const getDropdownButton = (dropdown) =>
  dropdown?.querySelector(".checkbox-dropdown-button") || null;

const getDropdownPanel = (dropdown) =>
  dropdown?.querySelector(".checkbox-dropdown-panel") || null;

const getDropdownSummaryEl = (dropdown) =>
  dropdown?.querySelector(".checkbox-dropdown-summary") || null;

const closeDropdown = (dropdown) => {
  const button = getDropdownButton(dropdown);
  const panel = getDropdownPanel(dropdown);
  if (!button || !panel) {
    return;
  }
  panel.hidden = true;
  dropdown.classList.remove("drop-up");
  button.setAttribute("aria-expanded", "false");
};

// Open the panel above the button when there isn't enough room below it (e.g.
// the Branch panel near the bottom of the window would otherwise overflow).
const positionDropdownPanel = (dropdown) => {
  const button = getDropdownButton(dropdown);
  const panel = getDropdownPanel(dropdown);
  if (!button || !panel) {
    return;
  }
  const buttonRect = button.getBoundingClientRect();
  const spaceBelow = window.innerHeight - buttonRect.bottom;
  const spaceAbove = buttonRect.top;
  const needed = panel.offsetHeight + 4;
  const dropUp = spaceBelow < needed && spaceAbove > spaceBelow;
  dropdown.classList.toggle("drop-up", dropUp);
};

const closeAllDropdowns = (except) => {
  [osDropdown, branchDropdown].forEach((dropdown) => {
    if (dropdown && dropdown !== except) {
      closeDropdown(dropdown);
    }
  });
};

const toggleDropdown = (dropdown) => {
  const button = getDropdownButton(dropdown);
  const panel = getDropdownPanel(dropdown);
  if (!button || !panel || button.disabled) {
    return;
  }
  const willOpen = panel.hidden;
  closeAllDropdowns(dropdown);
  panel.hidden = !willOpen;
  button.setAttribute("aria-expanded", willOpen ? "true" : "false");
  if (willOpen) {
    // Panel must be visible before we can measure its height.
    positionDropdownPanel(dropdown);
  }
};

const setDropdownDisabled = (dropdown, disabled) => {
  const button = getDropdownButton(dropdown);
  if (!button) {
    return;
  }
  button.disabled = disabled;
  if (disabled) {
    closeDropdown(dropdown);
  }
};

// ── OS dropdown ───────────────────────────────────────────────────────────
const getOsCheckboxes = () =>
  osDropdown
    ? Array.from(osDropdown.querySelectorAll(".checkbox-dropdown-option input"))
    : [];

const getSelectedOsValues = () =>
  getOsCheckboxes()
    .filter((box) => box.checked)
    .map((box) => box.value);

const updateOsSummary = () => {
  const summary = getDropdownSummaryEl(osDropdown);
  if (!summary) {
    return;
  }
  const selected = getSelectedOsValues();
  if (selected.length === 0) {
    summary.textContent = t("dropdown.none");
  } else {
    summary.textContent = selected.map((os) => formatOsLabel(os)).join(", ");
  }
};

if (osDropdown) {
  const button = getDropdownButton(osDropdown);
  if (button) {
    button.addEventListener("click", () => toggleDropdown(osDropdown));
  }
  getOsCheckboxes().forEach((box) => {
    box.addEventListener("change", () => {
      updateOsSummary();
      syncAddToQueueButton();
    });
  });
  updateOsSummary();
}

// ── Branch dropdown ───────────────────────────────────────────────────────
// `public` is always present and cannot be removed. Typed branches are stored
// in branchState and rendered as rows with an inline optional password field.
const branchState = {
  // entries: { name, checked, password, removable }
  entries: [{ name: "public", checked: true, password: "", removable: false }],
};

const getSelectedBranches = () =>
  branchState.entries
    .filter((entry) => entry.checked)
    .map((entry) => ({ name: entry.name, password: entry.password || "" }));

const updateBranchSummary = () => {
  const summary = getDropdownSummaryEl(branchDropdown);
  if (!summary) {
    return;
  }
  const selected = getSelectedBranches();
  if (selected.length === 0) {
    summary.textContent = t("dropdown.none");
  } else {
    summary.textContent = selected.map((entry) => entry.name).join(", ");
  }
};

const renderBranchOptions = () => {
  if (!branchOptionsContainer) {
    return;
  }
  branchOptionsContainer.textContent = "";
  branchState.entries.forEach((entry, index) => {
    const row = document.createElement("div");
    row.className = "branch-option";

    const main = document.createElement("label");
    main.className = "branch-option-main";

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = entry.checked;
    checkbox.addEventListener("change", () => {
      entry.checked = checkbox.checked;
      updateBranchSummary();
      syncAddToQueueButton();
    });

    const name = document.createElement("span");
    name.className = "branch-option-name";
    name.textContent = entry.name;

    main.appendChild(checkbox);
    main.appendChild(name);
    row.appendChild(main);

    const passwordInput = document.createElement("input");
    passwordInput.type = "password";
    passwordInput.className = "branch-option-password";
    passwordInput.value = entry.password || "";
    passwordInput.placeholder = t("branch.passwordPlaceholder");
    passwordInput.addEventListener("input", () => {
      entry.password = passwordInput.value;
    });
    row.appendChild(passwordInput);

    if (entry.removable) {
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "branch-option-remove";
      remove.textContent = "✕";
      remove.title = t("branch.remove");
      remove.addEventListener("click", () => {
        branchState.entries.splice(index, 1);
        renderBranchOptions();
        updateBranchSummary();
        syncAddToQueueButton();
      });
      row.appendChild(remove);
    }

    branchOptionsContainer.appendChild(row);
  });
};

const addBranchEntry = () => {
  if (!branchAddInput) {
    return;
  }
  const name = branchAddInput.value.trim();
  if (!name) {
    return;
  }
  const exists = branchState.entries.some(
    (entry) => entry.name.toLowerCase() === name.toLowerCase(),
  );
  if (exists) {
    branchAddInput.value = "";
    return;
  }
  branchState.entries.push({
    name,
    checked: true,
    password: "",
    removable: true,
  });
  branchAddInput.value = "";
  renderBranchOptions();
  updateBranchSummary();
  syncAddToQueueButton();
};

if (branchDropdown) {
  const button = getDropdownButton(branchDropdown);
  if (button) {
    button.addEventListener("click", () => toggleDropdown(branchDropdown));
  }
  if (branchAddButton) {
    branchAddButton.addEventListener("click", addBranchEntry);
  }
  if (branchAddInput) {
    branchAddInput.addEventListener("keydown", (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        addBranchEntry();
      }
    });
  }
  renderBranchOptions();
  updateBranchSummary();
}

// ── Profile dropdown ──────────────────────────────────────────────────────
// Each row separates the two selection actions: the checkbox toggles whether a
// profile is generated at job time (settingsState.selectedProfiles), while
// clicking the name loads it into the editor scratchpad. Built-ins (standard,
// crew) cannot be deleted, so they show no trash icon.
// The collapsed dropdown button reflects the profile currently loaded in the
// editor (updated on name-click load and on save), not the generation checkbox
// selection — that lives in the expanded rows.
const updateProfileSummary = () => {
  const summary = getDropdownSummaryEl(profileDropdown);
  if (!summary) {
    return;
  }
  summary.textContent = templateState.editorProfileName
    ? profileDisplayName(templateState.editorProfileName)
    : t("dropdown.none");
};

const renderProfileOptions = () => {
  if (!profileOptionsContainer) {
    return;
  }
  profileOptionsContainer.textContent = "";

  // Header clarifying that the checkboxes pick which profiles get generated for
  // real job runs (distinct from clicking a name to edit it).
  const header = document.createElement("div");
  header.className = "profile-option-header";
  header.textContent = t("template.profile.generateHint");
  profileOptionsContainer.appendChild(header);

  profileState.profiles.forEach((profile) => {
    const row = document.createElement("div");
    row.className = "profile-option";
    if (
      profile.name.toLowerCase() ===
      String(templateState.editorProfileName || "").toLowerCase()
    ) {
      row.classList.add("is-editing");
    }

    const main = document.createElement("label");
    main.className = "profile-option-main";

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.title = t("template.profile.generateHint");
    checkbox.checked = settingsState.selectedProfiles.includes(profile.name);
    checkbox.addEventListener("change", () => {
      const set = new Set(settingsState.selectedProfiles);
      if (checkbox.checked) {
        set.add(profile.name);
      } else {
        set.delete(profile.name);
      }
      settingsState.selectedProfiles = profileState.profiles
        .map((p) => p.name)
        .filter((name) => set.has(name));
      saveSettings();
      updateProfileSummary();
    });
    main.appendChild(checkbox);

    const name = document.createElement("button");
    name.type = "button";
    name.className = "profile-option-name";
    name.textContent = profileDisplayName(profile.name);
    name.title = t("template.profile.editHint");
    name.addEventListener("click", async () => {
      if (
        profile.name.toLowerCase() ===
        String(templateState.editorProfileName || "").toLowerCase()
      ) {
        return;
      }
      if (!(await confirmDiscardScratchpad())) {
        return;
      }
      loadProfileIntoEditor(profile.name);
      setTemplateStatus(t("template.status.loaded"));
    });
    main.appendChild(name);
    row.appendChild(main);

    if (!profile.builtin) {
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "profile-option-remove";
      remove.textContent = "🗑";
      remove.title = t("template.profile.deleteHint");
      remove.addEventListener("click", (event) => {
        event.stopPropagation();
        void deleteProfile(profile.name);
      });
      row.appendChild(remove);
    }

    profileOptionsContainer.appendChild(row);
  });
};

if (profileDropdown) {
  const button = getDropdownButton(profileDropdown);
  if (button) {
    button.addEventListener("click", () => toggleDropdown(profileDropdown));
  }
  updateProfileSummary();
}

// Close dropdowns when clicking outside of them.
document.addEventListener("click", (event) => {
  if (osDropdown && !osDropdown.contains(event.target)) {
    closeDropdown(osDropdown);
  }
  if (branchDropdown && !branchDropdown.contains(event.target)) {
    closeDropdown(branchDropdown);
  }
  if (profileDropdown && !profileDropdown.contains(event.target)) {
    closeDropdown(profileDropdown);
  }
});

const tauriEvent = window.__TAURI__?.event;
const tauriInvoke = window.__TAURI__?.core?.invoke;

const warnOrphanEvent = (eventName, payload) => {
  console.debug(
    `[OmniPacker] Dropped ${eventName} (no running job).`,
    payload,
  );
};

if (tauriEvent?.listen) {
  tauriEvent.listen("dd:log", (event) => {
    const job = resolveEventJob(event.payload);
    if (!job) {
      warnOrphanEvent("dd:log", event.payload);
      return;
    }
    appendLogToJob(job, event.payload);
    if (
      event.payload?.line?.includes(
        "Couldn't find any depots to download for app",
      )
    ) {
      pushJobLog(job, t("dd.noDepots"));
    }
    // Output still arriving after a job ended must not reopen a sign-in window.
    if (!isRunningJob(job.id)) {
      scheduleConsoleRender();
      return;
    }
    updateQrCapture(job, event.payload);
    if (job.qrEnabled && qrLoginSuccessMatches(event.payload?.line ?? "")) {
      rememberQrLogin(job, event.payload?.line ?? "");
      closeQrModal();
    }

    // Steam Guard mobile app confirmation detection
    const logLine = event.payload?.line ?? "";
    if (steamGuardPromptMatches(logLine)) {
      job.steamGuardPending = true;
      openSteamGuardModal();
    }
    if (job.steamGuardPending && steamGuardConfirmedMatches(logLine)) {
      job.steamGuardPending = false;
      closeSteamGuardModal();
    }

    const codeKind = steamGuardCodePromptKind(logLine);
    if (codeKind) {
      job.steamGuardEmailPending = true;
      openSteamGuardEmailModal(codeKind, logLine, job.id);
    }
    if (steamGuardEmailFailureMatches(logLine)) {
      job.steamGuardEmailPending = false;
      closeSteamGuardEmailModal();
    }
    if (steamGuardEmailInvalidCodeMatches(logLine)) {
      requestSteamGuardEmailRetry(job);
    }
    scheduleConsoleRender();
  });

  tauriEvent.listen("dd:status", (event) => {
    const job = resolveEventJob(event.payload);
    if (!job) {
      warnOrphanEvent("dd:status", event.payload);
      return;
    }
    const nextStatus = mapStatusToJobState(event.payload);
    if (nextStatus) {
      const wasRunning = jobState.runningJobId === job.id;
      const retryRequested =
        steamGuardEmailRetryState.requested &&
        steamGuardEmailRetryState.jobId === job.id;
      const isTerminal =
        nextStatus === "done" ||
        nextStatus === "failed" ||
        nextStatus === "cancelled";
      if (retryRequested && wasRunning && isTerminal) {
        resetJobForRetry(job);
        jobState.runningJobId = null;
        steamGuardEmailRetryState.requested = false;
        steamGuardEmailRetryState.jobId = null;
        closeQrModal();
        closeSteamGuardModal();
        closeSteamGuardEmailModal();
        renderAll();
        void startJob();
        return;
      }
      // Finalizing counts as running, which would read "Downloading" again.
      if (!(job.status === "verifying" && nextStatus === "running")) {
        job.status = nextStatus;
      }
      if (nextStatus === "compressing") {
        if (!Number.isFinite(job.compressionProgress)) {
          job.compressionProgress = 0;
        }
      } else {
        // The archive test reports through the same events, from 0 again.
        job.compressionProgress = nextStatus === "testing" ? 0 : null;
      }
      job.hashProgress = nextStatus === "hashing" ? 0 : null;
      if (nextStatus === "verifying") {
        job.verifyProgress = 0;
      }
      // A user cancel halts the entire queue rather than advancing to the next
      // job. The backend emits "cancelled" for both download- and
      // compression-phase cancels; everything else advances as before.
      const wasCancelled = event.payload?.status === "cancelled";
      if (wasRunning && isTerminal) {
        jobState.runningJobId = null;
        // A cancel-confirm left open is moot once the job has ended.
        if (cancelConfirmOpen) {
          closeGenericConfirm(false);
        }
        closeQrModal();
        closeSteamGuardModal();
        closeSteamGuardEmailModal();
      }
      renderAll();
      if (wasRunning && isTerminal) {
        const nextJob = wasCancelled ? null : getNextQueuedJob();
        if (nextJob) {
          void startJob();
        } else {
          // The queue run is over (finished, failed out, or cancelled).
          authState.rememberedUsername = null;
          clearStoredTokenIfUnsaved();
        }
      }
    }
  });

  tauriEvent.listen("dd:output_conflict", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:output_conflict", payload);
    } else {
      pushJobLog(job, t("output.conflict.log", { path: payload.outputPath || "" }));
      renderAll();
    }
    openOutputConflictModal(payload);
  });

  tauriEvent.listen("dd:compression_summary", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:compression_summary", payload);
      return;
    }
    job.compressionSummary = {
      level: String(payload.level || ""),
      elapsedSecs: Number(payload.elapsedSecs) || 0,
      sourceBytes: Number(payload.sourceBytes) || 0,
      archiveBytes: Number(payload.archiveBytes) || 0,
    };
    renderQueue();
  });

  tauriEvent.listen("dd:build_mismatch", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:build_mismatch", payload);
      return;
    }
    job.buildMismatch = {
      downloadedBuild: String(payload.downloadedBuild ?? ""),
      latestBuild: String(payload.latestBuild ?? ""),
    };
    renderQueue();
  });

  tauriEvent.listen("dd:failed_links", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:failed_links", payload);
      return;
    }
    job.failedLinks = Number(payload.count) || 0;
    renderQueue();
  });

  // Listen for DepotDownloader download progress
  tauriEvent.listen("dd:progress", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:progress", payload);
      return;
    }
    setDownloadProgress(job, payload);
  });

  tauriEvent.listen("dd:hash_progress", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:hash_progress", payload);
      return;
    }
    const percent = Number(payload.percent);
    if (job.status === "hashing" && Number.isFinite(percent)) {
      job.hashProgress = percent;
      updateProgressBars(job);
    }
  });

  tauriEvent.listen("dd:verify_progress", (event) => {
    const payload = event.payload ?? {};
    const job = resolveEventJob(payload);
    if (!job) {
      warnOrphanEvent("dd:verify_progress", payload);
      return;
    }
    const percent = Number(payload.percent);
    if (job.status === "verifying" && Number.isFinite(percent)) {
      job.verifyProgress = percent;
      updateProgressBars(job);
    }
  });

  // Listen for 7-Zip logs during compression
  tauriEvent.listen("7z:log", (event) => {
    const job = getRunningJob();
    if (!job) {
      warnOrphanEvent("7z:log", event.payload);
      return;
    }

    const line = event.payload?.line ?? "";
    const stream = event.payload?.stream ? `[7z:${event.payload.stream}] ` : "[7z] ";
    pushJobLog(job, `${stream}${line}`, { forwardToDebug: false });
    scheduleConsoleRender();
  });

  tauriEvent.listen("7z:progress", (event) => {
    const job = getRunningJob();
    if (!job) {
      warnOrphanEvent("7z:progress", event.payload);
      return;
    }
    const percent = Number(event.payload?.percent);
    if (!Number.isFinite(percent)) {
      return;
    }
    setCompressionProgress(job, percent);
  });

  // Listen for 7-Zip status (for debugging)
  tauriEvent.listen("7z:status", (event) => {
    const job = getRunningJob();
    if (!job) {
      warnOrphanEvent("7z:status", event.payload);
      return;
    }

    if (event.payload?.status) {
      pushJobLog(job, t("zip.status", { status: event.payload.status }));
      scheduleConsoleRender();
    }
  });
}

// Build job metadata object for backend
const buildJobMetadata = (job) => ({
  appId: job.appId || "unknown",
  os: job.os || "Windows x64",
  language: job.language || "english",
  depotIds: (job.depotSelection || []).map((entry) => entry.depotId),
  manifestIds: (job.depotSelection || []).map((entry) => entry.manifestId || ""),
  buildIdOverride: job.buildIdOverride || "",
  branch: job.branch || "public",
  branchPassword: job.branchPassword || "",
  username: job.username || "",
  password: job.password || "",
  qrEnabled: Boolean(job.qrEnabled),
  // When the user has not saved their credentials, tell DepotDownloader to wipe
  // its stored login token after the final queue job. Earlier jobs still reuse
  // the token (no Steam Guard re-prompt mid-queue); nothing persists afterward.
  clearToken: !hasSavedLogin() && isLastQueuedJob(job),
  skipCompression: settingsState.skipCompression,
  compressionPasswordEnabled: settingsState.compressionPasswordEnabled,
  compressionPassword: settingsState.compressionPassword,
  customCompressionArgs: settingsState.customCompressionArgs,
  splitVolumeSize: resolveSplitVolumeSize(),
  compressionLevel: settingsState.compressionLevel,
  verifyDownload: settingsState.verifyDownload,
  addAppidFile: settingsState.addAppidFile,
  testArchive: settingsState.testArchive,
  createChecksumFile: settingsState.createChecksumFile,
  // Global uploader handle, fed into the {{username}} token.
  uploaderName: settingsState.uploaderName || "",
  // Resolved upload date (manual text or today's date), fed into {{upload_date}}.
  uploadDate: resolveUploadDate(),
  // Resolved profiles selected for generation. Each yields its own .txt.
  templateProfiles: resolveSelectedProfilesForGeneration(),
});

// Resolves the names in settingsState.selectedProfiles into { name, blocks }
// payloads for the backend, expanding built-ins from their presets. Unknown
// names are skipped; an empty result lets the backend fall back to the default.
const resolveSelectedProfilesForGeneration = () =>
  settingsState.selectedProfiles
    .map((name) => {
      const profile = findProfile(name);
      if (!profile) {
        return null;
      }
      let blocks;
      try {
        blocks = parseTemplatePayload(profile.payload);
      } catch (error) {
        return null;
      }
      return {
        name: profile.name,
        blocks: serializeTemplateBlocks(blocks).blocks,
      };
    })
    .filter((entry) => entry !== null);

const startJob = async () => {
  if (jobState.runningJobId) {
    const selectedJob = getSelectedJob();
    const message = t("job.runningMessage");
    if (selectedJob) {
      pushJobLog(selectedJob, message);
      renderAll();
    } else {
      console.debug(`[OmniPacker] ${message}`);
    }
    return;
  }

  const selectedJob = getSelectedJob();
  const jobToRun = getNextQueuedJob();

  if (!jobToRun) {
    if (selectedJob) {
      pushJobLog(selectedJob, t("job.noQueued"));
      renderAll();
    } else {
      console.debug("[OmniPacker] No queued jobs.");
    }
    return;
  }

  syncAuthFromForm(jobToRun);
  applyRememberedAuth(jobToRun);
  // Snapshot the compression decision so the total progress bar weights the
  // download/compression split consistently for this job.
  jobToRun.willCompress = !settingsState.skipCompression;
  jobState.runningJobId = jobToRun.id;
  jobState.selectedJobId = jobToRun.id;
  renderAll();

  if (jobToRun.qrEnabled) {
    openQrModal();
    updateQrModalText(t("qr.waiting"));
  }

  if (!tauriInvoke) {
    jobToRun.status = "failed";
    pushJobLog(jobToRun, t("job.tauriUnavailable"));
    console.debug("[OmniPacker] Tauri invoke unavailable for Start.");
    jobState.runningJobId = null;
    closeQrModal();
    closeSteamGuardModal();
    renderAll();
    return;
  }

  try {
    const jobMetadata = buildJobMetadata(jobToRun);
    try {
      const outputFolder = await tauriInvoke("get_output_folder");
      if (outputFolder) {
        pushJobLog(jobToRun, t("job.outputDir", { path: outputFolder }));
        renderAll();
      }
    } catch (error) {
      pushJobLog(jobToRun, t("job.outputDirError", { error }));
      renderAll();
    }
    pushJobLog(jobToRun, t("job.selectedOs", { os: formatOsLabel(jobToRun.os) }));
    pushJobLog(jobToRun, t("job.starting", { appId: jobToRun.appId }));
    renderAll();
    // Backend returns the job_id (staging directory name)
    const backendJobId = await tauriInvoke("run_depotdownloader", { job: jobMetadata });
    jobToRun.backendJobId = backendJobId;
  } catch (error) {
    jobToRun.status = "failed";
    pushJobLog(jobToRun, t("job.startFailed", { error }));
    jobState.runningJobId = null;
    closeQrModal();
    authState.rememberedUsername = null;
    clearStoredTokenIfUnsaved();
    renderAll();
  }
};

// True while the cancel-confirm dialog is up, so a job ending on its own can
// dismiss it (the dialog is shared with the template editor).
let cancelConfirmOpen = false;

const cancelJob = async () => {
  if (!jobState.runningJobId) {
    console.debug("[OmniPacker] No job is running.");
    return;
  }

  const job = jobState.jobs.get(jobState.runningJobId);
  if (!job) {
    console.warn("[OmniPacker] Running job not found in state.");
    return;
  }

  // The Start button becomes Cancel and keeps keyboard focus, so a stray
  // Enter/Space hours into a large download or compression used to kill the
  // job outright. Require an explicit confirmation.
  cancelConfirmOpen = true;
  const confirmed = await openGenericConfirm(
    t("job.cancelConfirm.title"),
    t(
      job.status === "hashing"
        ? "job.cancelConfirm.hashingMessage"
        : "job.cancelConfirm.message",
    ),
  ).finally(() => {
    cancelConfirmOpen = false;
  });
  // The job may have finished (or the queue moved on) while the dialog was up.
  if (!confirmed || jobState.runningJobId !== job.id) {
    return;
  }

  await performCancel(job);
};

const performCancel = async (job) => {
  try {
    pushJobLog(job, t("job.canceling"));
    renderAll();

    // Testing and hashing share the archive phase's cancel flag.
    const command = ["compressing", "testing", "hashing"].includes(job.status)
      ? "cancel_7zip"
      : "cancel_depotdownloader";
    await tauriInvoke(command);

    pushJobLog(job, t("job.cancelled"));
    renderAll();
  } catch (error) {
    const errorMsg = t("job.cancelFailed", { error });
    pushJobLog(job, errorMsg);
    console.error("[OmniPacker]", errorMsg);
    renderAll();
  }
};

const updateStartButtonState = () => {
  if (!startButton) return;

  if (isQueueRunning()) {
    startButton.textContent = t("action.cancel");
    startButton.classList.add("cancel-mode");
  } else {
    startButton.textContent = t("action.start");
    startButton.classList.remove("cancel-mode");
  }
};

if (startButton) {
  startButton.addEventListener("click", () => {
    if (isQueueRunning()) {
      void cancelJob();
    } else {
      void startJob();
    }
  });
}

const openOutputFolder = async () => {
  if (!tauriInvoke) {
    appendSystemMessage(t("output.unavailable"));
    return;
  }

  try {
    await tauriInvoke("open_output_folder");
  } catch (error) {
    appendSystemMessage(t("output.failed", { error }));
  }
};

if (openOutputButton) {
  openOutputButton.addEventListener("click", () => {
    void openOutputFolder();
  });
}

const saveLoginDetails = async () => {
  const username = steamUsernameInput?.value?.trim() ?? "";
  const password = steamPasswordInput?.value ?? "";

  if (!username || !password) {
    alert(t("auth.saveMissing"));
    return;
  }

  if (!tauriInvoke) {
    alert(t("auth.saveFailed", { error: t("auth.tauriUnavailable") }));
    return;
  }

  try {
    await tauriInvoke("save_login_data", { username, password });
    setSavedLogin({ username, password });
    renderAll();
  } catch (error) {
    alert(t("auth.saveFailed", { error: String(error) }));
  }
};

const loadSavedLoginDetails = async () => {
  if (!tauriInvoke) {
    return;
  }

  try {
    const saved = await tauriInvoke("load_login_data");
    if (saved?.username && saved?.password) {
      setSavedLogin(saved);
      renderAll();
    }
  } catch (error) {
    console.debug("[OmniPacker] Failed to load login data:", error);
  }
};

const deleteSavedLoginDetails = async () => {
  if (!tauriInvoke) {
    alert(t("auth.deleteFailed", { error: t("auth.tauriUnavailable") }));
    return;
  }

  try {
    await tauriInvoke("delete_login_data");
    setSavedLogin(null);
    renderAll();
  } catch (error) {
    alert(t("auth.deleteFailed", { error: String(error) }));
  }
};

// One "Add to Queue" click fans out into the cartesian product of the checked
// OS arches and the checked branches, all sharing the same credentials. With a
// single OS and a single branch this behaves exactly like the old single-job
// flow.
const addJobToQueue = () => {
  // Validate the AppID up front: an empty or non-numeric value would queue a
  // job as "unknown" that only fails later with a confusing DD error.
  const appIdValue = appIdInput?.value?.trim() || "";
  if (!/^\d+$/.test(appIdValue)) {
    window.alert(t("queue.appIdInvalid"));
    appIdInput?.focus();
    return;
  }
  const credentials = getCredentialSnapshot();
  const osValues = getSelectedOsValues();
  const branches = getSelectedBranches();
  if (osValues.length === 0 || branches.length === 0) {
    return;
  }
  // The advanced selection was picked for a specific AppID; never apply it
  // to a different game typed afterwards.
  const advanced =
    advancedState.appId === appIdValue ? getAdvancedSelection() : { depotSelection: [], buildIdOverride: "" };
  // Hand-picked depots override DepotDownloader's OS filter, so fanning one
  // selection out across several OS/branch combos would label e.g. Windows
  // depots as a Linux build. Require a single combination.
  if (advanced.depotSelection.length > 0 && (osValues.length > 1 || branches.length > 1)) {
    window.alert(t("advanced.errorSingleCombo"));
    return;
  }

  let lastJob = null;
  osValues.forEach((os) => {
    branches.forEach((branch) => {
      lastJob = createJob({
        ...credentials,
        ...advanced,
        os,
        branch: branch.name,
        branchPassword: branch.password,
      });
      lastJob.status = "queued";
    });
  });

  if (lastJob) {
    jobState.selectedJobId = lastJob.id;
  }
  if (appIdInput) {
    appIdInput.value = "";
  }
  resetAdvancedState();
  renderAll();
};

if (addToQueueButton) {
  addToQueueButton.addEventListener("click", addJobToQueue);
}

if (clearQueueButton) {
  clearQueueButton.addEventListener("click", () => {
    clearQueuedJobs();
    renderAll();
  });
}

if (appIdInput) {
  appIdInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      addJobToQueue();
    }
  });
}

const copyQrText = async () => {
  const selectedJob = getSelectedJob();
  const text = selectedJob?.qrText;
  if (!text) {
    return;
  }
  if (navigator?.clipboard?.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const textarea = document.createElement("textarea");
  textarea.value = text;
  document.body.appendChild(textarea);
  textarea.select();
  document.execCommand("copy");
  document.body.removeChild(textarea);
};

// Locale for number formatting, from the UI language (decimal comma in fr/de/es/ru).
const numberLocale = () => settingsState.language || "en";

// Binary units, matching the backend log line and how 7-Zip/Windows report sizes.
const formatCardBytes = (bytes) => {
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let value = Number(bytes) || 0;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  if (unit === 0) {
    return `${Math.round(value)} B`;
  }
  const number = value.toLocaleString(numberLocale(), {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
  return `${number} ${units[unit]}`;
};

const formatCardElapsed = (totalSecs) => {
  const secs = Math.max(0, Math.round(totalSecs));
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  const pad = (n) => String(n).padStart(2, "0");
  if (h > 0) return `${h}h ${pad(m)}m`;
  if (m > 0) return `${m}m ${pad(s)}s`;
  return `${s}s`;
};

// e.g. "41.2 GiB (29% of 142.1 GiB) · 12m 34s · Ultra"
const formatCompressionCardLine = (summary) => {
  const level = COMPRESSION_LEVELS.includes(summary.level)
    ? t(`queue.statsLevel.${summary.level}`)
    : summary.level;
  const percent =
    summary.sourceBytes > 0
      ? Math.round((summary.archiveBytes / summary.sourceBytes) * 100)
      : null;
  return t(percent === null ? "queue.statsNoRatio" : "queue.stats", {
    size: formatCardBytes(summary.archiveBytes),
    percent: percent === null ? "" : percent.toLocaleString(numberLocale()),
    source: formatCardBytes(summary.sourceBytes),
    time: formatCardElapsed(summary.elapsedSecs),
    level,
  });
};

const renderQueue = () => {
  if (!queueList) {
    return;
  }

  queueList.innerHTML = "";

  if (jobState.order.length === 0) {
    const empty = document.createElement("div");
    empty.className = "queue-empty";
    empty.textContent = t("queue.empty");
    queueList.appendChild(empty);
    if (clearQueueButton) {
      clearQueueButton.disabled = true;
    }
    return;
  }

  if (clearQueueButton) {
    clearQueueButton.disabled = isQueueRunning();
  }

  for (let index = 0; index < jobState.order.length; index += 1) {
    const jobId = jobState.order[index];
    const job = jobState.jobs.get(jobId);
    if (!job) {
      continue;
    }
    const row = document.createElement("div");
    row.setAttribute("role", "option");
    row.tabIndex = 0;
    row.className = "queue-item";
    row.dataset.jobId = job.id;

    if (job.id === jobState.selectedJobId) {
      row.classList.add("selected");
    }

    if (job.status === "failed") {
      row.classList.add("failed");
    } else if (job.status === "cancelled") {
      row.classList.add("cancelled");
    }

    const header = document.createElement("div");
    header.className = "queue-item-header";
    header.textContent = t("queue.appId", { appId: job.appId });

    const top = document.createElement("div");
    top.className = "queue-item-top";

    const status = document.createElement("div");
    status.className = `queue-item-status status-${job.status}`;
    // The running phase is really the download phase once dd:progress arrives.
    status.textContent =
      job.status === "running" && job.downloadProgress
        ? t("queue.status.downloading")
        : formatStatus(job.status);

    const controls = document.createElement("div");
    controls.className = "queue-item-controls";

    const isRunning = isRunningJob(job.id);
    const queueRunning = isQueueRunning();
    const disableReason = queueRunning
      ? t("queue.running")
      : t("queue.noReorder");

    const upButton = document.createElement("button");
    upButton.type = "button";
    upButton.className = "queue-btn queue-btn-up";
    upButton.textContent = "▲";
    upButton.disabled = queueRunning || isRunning || index === 0;
    if (upButton.disabled) {
      upButton.title = queueRunning
        ? disableReason
        : isRunning
          ? disableReason
          : t("queue.atTop");
    }
    upButton.addEventListener("click", (event) => {
      event.stopPropagation();
      moveJob(job.id, -1);
      renderAll();
    });

    const downButton = document.createElement("button");
    downButton.type = "button";
    downButton.className = "queue-btn queue-btn-down";
    downButton.textContent = "▼";
    downButton.disabled =
      queueRunning || isRunning || index === jobState.order.length - 1;
    if (downButton.disabled) {
      downButton.title = queueRunning
        ? disableReason
        : isRunning
          ? disableReason
          : t("queue.atBottom");
    }
    downButton.addEventListener("click", (event) => {
      event.stopPropagation();
      moveJob(job.id, 1);
      renderAll();
    });

    const removeButton = document.createElement("button");
    removeButton.type = "button";
    removeButton.className = "queue-btn queue-btn-trash";
    removeButton.textContent = "🗑";
    removeButton.disabled = queueRunning || isRunning;
    if (removeButton.disabled) {
      removeButton.title = disableReason;
    }
    removeButton.addEventListener("click", (event) => {
      event.stopPropagation();
      removeJob(job.id);
      renderAll();
    });

    controls.appendChild(upButton);
    controls.appendChild(downButton);
    if (job.status === "failed" || job.status === "cancelled") {
      const retryButton = document.createElement("button");
      retryButton.type = "button";
      retryButton.className = "queue-btn queue-btn-retry";
      retryButton.textContent = "\u21BB";
      retryButton.disabled = queueRunning;
      retryButton.title = queueRunning ? t("queue.running") : t("queue.retry");
      retryButton.setAttribute("aria-label", t("queue.retry"));
      retryButton.addEventListener("click", (event) => {
        event.stopPropagation();
        retryJob(job.id);
        renderAll();
      });
      controls.appendChild(retryButton);
    }
    controls.appendChild(removeButton);

    top.appendChild(status);
    top.appendChild(controls);

    const meta = document.createElement("div");
    meta.className = "queue-item-meta";
    meta.textContent = t("queue.meta", {
      branch: job.branch || "public",
      os: formatOsLabel(job.os),
    });
    if (job.depotSelection?.length) {
      const pinned = job.depotSelection.some((entry) => entry.manifestId);
      meta.textContent += ` • ${t(pinned ? "advanced.summaryPinned" : "advanced.summaryDepots", {
        count: job.depotSelection.length,
      })}`;
    }
    if (job.language && job.language !== "english") {
      // Show the endonym from the picker (e.g. "Deutsch") rather than the code.
      const option = Array.from(gameLanguageSelect?.options || []).find(
        (opt) => opt.value === job.language,
      );
      meta.textContent += ` • ${option?.textContent || job.language}`;
    }

    row.appendChild(header);
    row.appendChild(top);

    const progressBars = getProgressBars(job);
    if (progressBars.length > 0) {
      const progressRows = document.createElement("div");
      progressRows.className = "queue-item-progress-rows";

      for (const { name, percent } of progressBars) {
        const caption = document.createElement("div");
        caption.className = "queue-item-progress-label queue-item-progress-name";
        caption.textContent = name;

        const label = document.createElement("div");
        label.className = "queue-item-progress-label queue-item-progress-percent";
        label.textContent = `${percent}%`;

        const bar = document.createElement("div");
        bar.className = "queue-item-progress";
        const fill = document.createElement("div");
        fill.className = "queue-item-progress-fill";
        fill.style.width = `${percent}%`;
        bar.appendChild(fill);

        progressRows.append(caption, label, bar);
      }
      row.appendChild(progressRows);
    }

    row.appendChild(meta);

    if (job.status === "done" && job.compressionSummary) {
      const stats = document.createElement("div");
      stats.className = "queue-item-stats";
      stats.textContent = formatCompressionCardLine(job.compressionSummary);
      row.appendChild(stats);
    }

    if (job.buildMismatch) {
      const warning = document.createElement("div");
      warning.className = "queue-item-warning";
      warning.textContent = t("queue.buildMismatch", {
        downloaded: job.buildMismatch.downloadedBuild,
        latest: job.buildMismatch.latestBuild,
      });
      row.appendChild(warning);
    }

    if (job.failedLinks > 0) {
      const warning = document.createElement("div");
      warning.className = "queue-item-warning";
      warning.textContent = t("queue.failedLinks", { count: job.failedLinks });
      row.appendChild(warning);
    }

    row.addEventListener("click", () => {
      jobState.selectedJobId = job.id;
      renderAll();
    });
    row.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        jobState.selectedJobId = job.id;
        renderAll();
      }
    });

    queueList.appendChild(row);
  }
};

const renderConsole = (force = false) => {
  if (!consoleOutput) {
    return;
  }
  if (!force && activeTab !== "console") {
    return;
  }

  if (consoleRenderState.timer) {
    window.clearTimeout(consoleRenderState.timer);
    consoleRenderState.timer = null;
  }

  const selectedJob = getSelectedJob();
  if (!selectedJob) {
    consoleOutput.value = t("console.noSelection");
    consoleRenderState.jobId = null;
    consoleRenderState.renderedLines = 0;
    consoleRenderState.needsFullRender = true;
    return;
  }

  // Follow new output only if the user is already at (or near) the bottom, so
  // scrolling up to read earlier lines isn't yanked back down on every new
  // log line. A fresh view (switching jobs, opening the tab) always starts at
  // the bottom. Capture this BEFORE touching .value: assigning a textarea's
  // value can reset its scroll position.
  const jobChanged = consoleRenderState.jobId !== selectedJob.id;
  const previousScrollTop = consoleOutput.scrollTop;
  const followOutput = force || jobChanged || isConsoleScrolledToBottom();

  if (jobChanged) {
    consoleRenderState.jobId = selectedJob.id;
    consoleRenderState.renderedLines = 0;
    consoleRenderState.needsFullRender = true;
  }

  if (consoleRenderState.renderedLines > selectedJob.logs.length) {
    consoleRenderState.needsFullRender = true;
  }

  if (selectedJob.logs.length === 0) {
    consoleOutput.value = "";
    consoleRenderState.renderedLines = 0;
    consoleRenderState.needsFullRender = false;
    return;
  }

  if (consoleRenderState.needsFullRender) {
    consoleOutput.value = selectedJob.logs.join("\n");
    consoleRenderState.renderedLines = selectedJob.logs.length;
    consoleRenderState.needsFullRender = false;
  } else if (consoleRenderState.renderedLines < selectedJob.logs.length) {
    const nextLines = selectedJob.logs.slice(consoleRenderState.renderedLines);
    const addition = nextLines.join("\n");
    consoleOutput.value = consoleOutput.value
      ? `${consoleOutput.value}\n${addition}`
      : addition;
    consoleRenderState.renderedLines = selectedJob.logs.length;
  }

  consoleOutput.scrollTop = followOutput
    ? consoleOutput.scrollHeight
    : previousScrollTop;
};

// Within this many pixels of the end counts as "at the bottom" (about one
// line), so a not-quite-flush scroll position still follows new output.
const CONSOLE_BOTTOM_THRESHOLD_PX = 24;

const isConsoleScrolledToBottom = () =>
  consoleOutput.scrollHeight - consoleOutput.scrollTop - consoleOutput.clientHeight <=
  CONSOLE_BOTTOM_THRESHOLD_PX;

const renderAll = () => {
  renderQueue();
  renderConsole();
  updateFormInputState();
  updateStartButtonState();
};

if (qrLoginToggle) {
  const syncQrLogin = () => {
    const enabled = qrLoginToggle.checked;
    const credentialsPanel = qrLoginToggle.closest(".credentials");
    credentialsPanel?.classList.toggle("qr-enabled", enabled);
    renderAll();
  };
  qrLoginToggle.addEventListener("change", syncQrLogin);
  syncQrLogin();
}

if (qrCopyButton) {
  qrCopyButton.addEventListener("click", () => {
    void copyQrText();
  });
}

// The sign-in windows cover the Cancel button, so each has its own. Only hiding
// one would leave the job waiting with no way back to it. Nothing has been
// downloaded at this point, so there is no confirm step.
const cancelSignIn = (closeModal) => () => {
  closeModal();
  const job = getRunningJob();
  if (job) {
    void performCancel(job);
  }
};

qrCancelButton?.addEventListener("click", cancelSignIn(closeQrModal));
steamGuardCancelButton?.addEventListener(
  "click",
  cancelSignIn(closeSteamGuardModal),
);
steamGuardEmailCancelButton?.addEventListener(
  "click",
  cancelSignIn(closeSteamGuardEmailModal),
);

if (steamGuardEmailSubmitButton) {
  steamGuardEmailSubmitButton.addEventListener("click", () => {
    void submitSteamGuardEmailCode();
  });
}

if (steamGuardEmailInput) {
  steamGuardEmailInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      void submitSteamGuardEmailCode();
    }
  });
}

if (saveLoginButton) {
  saveLoginButton.addEventListener("click", () => {
    void saveLoginDetails();
  });
}

// Settings modal event listeners
if (settingsButton) {
  settingsButton.addEventListener("click", openSettingsModal);
}

if (settingsCloseButton) {
  settingsCloseButton.addEventListener("click", closeSettingsModal);
}

if (templateEditorButton) {
  templateEditorButton.addEventListener("click", () => {
    void openTemplateEditor();
  });
}

if (templateCloseButton) {
  templateCloseButton.addEventListener("click", closeTemplateEditor);
}

if (templateAddBlockButton) {
  templateAddBlockButton.addEventListener("click", () => {
    const selected = templateBlockSelect?.value || "title";
    addTemplateBlock(selected);
  });
}

if (templateLoadButton) {
  templateLoadButton.addEventListener("click", () => {
    templateLoadInput?.click();
  });
}

if (templateLoadInput) {
  templateLoadInput.addEventListener("change", () => {
    const file = templateLoadInput.files?.[0];
    if (file) {
      importProfileFromFile(file);
    }
    templateLoadInput.value = "";
  });
}

if (templateSaveButton) {
  templateSaveButton.addEventListener("click", () => {
    openSaveProfileModal();
  });
}

if (templateOpenFolderButton) {
  templateOpenFolderButton.addEventListener("click", () => {
    void openProfilesFolder();
  });
}

if (templateSaveConfirmButton) {
  templateSaveConfirmButton.addEventListener("click", () => {
    void confirmSaveProfile();
  });
}

if (templateSaveCancelButton) {
  templateSaveCancelButton.addEventListener("click", () => {
    closeSaveProfileModal();
  });
}

if (templateSaveNameInput) {
  templateSaveNameInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      void confirmSaveProfile();
    } else if (event.key === "Escape") {
      event.preventDefault();
      closeSaveProfileModal();
    }
  });
}

if (templateSaveOverlay) {
  templateSaveOverlay.addEventListener("click", (event) => {
    if (event.target === templateSaveOverlay) {
      closeSaveProfileModal();
    }
  });
}

if (uploaderNameInput) {
  uploaderNameInput.addEventListener("input", () => {
    settingsState.uploaderName = uploaderNameInput.value;
    saveSettings();
    // Rebuild the chips so the {{username}} chip's "unset" styling tracks the
    // setting becoming (non-)empty.
    renderTemplateBuilder();
    renderTemplatePreview();
  });
}

if (uploadDateInput) {
  uploadDateInput.addEventListener("input", () => {
    settingsState.uploadDate = uploadDateInput.value;
    saveSettings();
    renderTemplateBuilder();
    renderTemplatePreview();
  });
}

if (uploadDateTodayToggle) {
  uploadDateTodayToggle.addEventListener("change", () => {
    settingsState.uploadDateUseToday = uploadDateTodayToggle.checked;
    saveSettings();
    syncUploadDateUI();
    renderTemplateBuilder();
    renderTemplatePreview();
  });
}

if (uploadDateFormatSelect) {
  uploadDateFormatSelect.addEventListener("change", () => {
    settingsState.uploadDateFormat = uploadDateFormatSelect.value;
    saveSettings();
    renderTemplateBuilder();
    renderTemplatePreview();
  });
}

if (templateGenericConfirmYes) {
  templateGenericConfirmYes.addEventListener("click", () => {
    closeGenericConfirm(true);
  });
}

if (templateGenericConfirmNo) {
  templateGenericConfirmNo.addEventListener("click", () => {
    closeGenericConfirm(false);
  });
}

if (templateGenericConfirmOverlay) {
  templateGenericConfirmOverlay.addEventListener("click", (event) => {
    if (event.target === templateGenericConfirmOverlay) {
      closeGenericConfirm(false);
    }
  });
}

if (outputConflictOverwriteButton) {
  outputConflictOverwriteButton.addEventListener("click", () => {
    void sendOutputConflictChoice("overwrite");
  });
}

if (outputConflictCopyButton) {
  outputConflictCopyButton.addEventListener("click", () => {
    void sendOutputConflictChoice("copy");
  });
}

if (outputConflictCancelButton) {
  outputConflictCancelButton.addEventListener("click", () => {
    void sendOutputConflictChoice("cancel");
  });
}

if (outputConflictOverlay) {
  outputConflictOverlay.addEventListener("click", (event) => {
    if (event.target === outputConflictOverlay && !outputConflictState.busy) {
      void sendOutputConflictChoice("cancel");
    }
  });
}

if (templateCopyButton) {
  templateCopyButton.addEventListener("click", () => {
    void copyTemplatePreview();
  });
}

if (skipCompressionToggle) {
  skipCompressionToggle.addEventListener("change", () => {
    settingsState.skipCompression = skipCompressionToggle.checked;
    saveSettings();
    syncChecksumFileToggle();
  });
}

if (verifyDownloadToggle) {
  verifyDownloadToggle.addEventListener("change", () => {
    settingsState.verifyDownload = verifyDownloadToggle.checked;
    saveSettings();
  });
}

if (appidFileToggle) {
  appidFileToggle.addEventListener("change", () => {
    settingsState.addAppidFile = appidFileToggle.checked;
    saveSettings();
  });
}

if (testArchiveToggle) {
  testArchiveToggle.addEventListener("change", () => {
    settingsState.testArchive = testArchiveToggle.checked;
    saveSettings();
  });
}

if (checksumFileToggle) {
  checksumFileToggle.addEventListener("change", () => {
    settingsState.createChecksumFile = checksumFileToggle.checked;
    saveSettings();
  });
}

if (compressionLevelSelect) {
  compressionLevelSelect.addEventListener("change", () => {
    if (COMPRESSION_LEVELS.includes(compressionLevelSelect.value)) {
      settingsState.compressionLevel = compressionLevelSelect.value;
      saveSettings();
    }
  });
}

// Commits the current output-dir field to the backend: clears the override when
// disabled or empty (a disabled path is still remembered here), otherwise
// validates+saves the path. Reflects backend
// errors (missing/unwritable folder) inline; the previous folder stays in effect.
const commitOutputDir = async () => {
  if (!tauriInvoke || !outputDirToggle) {
    return;
  }
  const enabled = outputDirToggle.checked;
  const path = (outputDirInput?.value || "").trim();

  if (!enabled || !path) {
    try {
      await tauriInvoke("clear_output_override");
      settingsState.outputDirEnabled = false;
      settingsState.outputDir = path;
      saveSettings();
      setOutputDirStatus("");
    } catch (error) {
      setOutputDirStatus(t("settings.outputDirError", { error }), true);
    }
    return;
  }

  try {
    await tauriInvoke("set_output_override", { path });
    settingsState.outputDirEnabled = true;
    settingsState.outputDir = path;
    saveSettings();
    setOutputDirStatus(t("settings.outputDirSaved"));
  } catch (error) {
    // The folder doesn't exist or isn't writable; surface the reason.
    setOutputDirStatus(t("settings.outputDirError", { error }), true);
  }
};

if (outputDirToggle) {
  outputDirToggle.addEventListener("change", () => {
    settingsState.outputDirEnabled = outputDirToggle.checked;
    syncOutputDirUI();
    saveSettings();
    if (outputDirToggle.checked) {
      // Focus the field so the user can type or click Browse immediately.
      outputDirInput?.focus();
      // Only commit if a path is already present; otherwise wait for input.
      if ((outputDirInput?.value || "").trim()) {
        void commitOutputDir();
      }
    } else {
      void commitOutputDir();
    }
  });
}

if (outputDirInput) {
  outputDirInput.addEventListener("change", () => {
    void commitOutputDir();
  });
}

if (outputDirBrowse) {
  outputDirBrowse.addEventListener("click", async () => {
    if (!tauriInvoke) {
      return;
    }
    try {
      const picked = await tauriInvoke("pick_output_folder");
      if (picked) {
        if (outputDirInput) {
          outputDirInput.value = picked;
        }
        await commitOutputDir();
      }
    } catch (error) {
      setOutputDirStatus(t("settings.outputDirError", { error }), true);
    }
  });
}

if (compressionPasswordToggle) {
  compressionPasswordToggle.addEventListener("change", () => {
    settingsState.compressionPasswordEnabled = compressionPasswordToggle.checked;
    syncCompressionPasswordUI(true);
    saveSettings();
  });
}

if (compressionPasswordInput) {
  // Keep the in-memory value current on every keystroke, but write it to disk
  // only once typing pauses (and on blur), not once per character.
  let passwordSaveTimer = null;
  const flushPasswordSave = () => {
    if (passwordSaveTimer) {
      window.clearTimeout(passwordSaveTimer);
      passwordSaveTimer = null;
    }
    persistCompressionPassword();
  };
  compressionPasswordInput.addEventListener("input", () => {
    settingsState.compressionPassword = compressionPasswordInput.value;
    if (passwordSaveTimer) {
      window.clearTimeout(passwordSaveTimer);
    }
    passwordSaveTimer = window.setTimeout(flushPasswordSave, 500);
  });
  compressionPasswordInput.addEventListener("blur", flushPasswordSave);
}

if (customCompressionArgsInput) {
  customCompressionArgsInput.addEventListener("input", () => {
    settingsState.customCompressionArgs = customCompressionArgsInput.value;
    saveSettings();
  });
}

if (splitArchiveToggle) {
  splitArchiveToggle.addEventListener("change", () => {
    settingsState.splitArchiveEnabled = splitArchiveToggle.checked;
    syncSplitArchiveUI();
    saveSettings();
  });
}

if (splitSizePreset) {
  splitSizePreset.addEventListener("change", () => {
    settingsState.splitSizePreset = splitSizePreset.value;
    syncSplitArchiveUI();
    saveSettings();
  });
}

if (splitCustomSize) {
  splitCustomSize.addEventListener("input", () => {
    settingsState.splitCustomSize = splitCustomSize.value;
    syncSplitArchiveUI();
    saveSettings();
  });
}

if (splitCustomUnit) {
  splitCustomUnit.addEventListener("change", () => {
    settingsState.splitCustomUnit = splitCustomUnit.value;
    saveSettings();
  });
}

if (defaultQrToggle) {
  defaultQrToggle.addEventListener("change", () => {
    settingsState.defaultQrLogin = defaultQrToggle.checked;
    saveSettings();
    applyDefaultQrLogin();
  });
}

if (languageSelect) {
  languageSelect.addEventListener("change", () => {
    settingsState.language = languageSelect.value;
    saveSettings();
    applyTranslations();
    renderAll();
    console.debug("[OmniPacker] Language changed to:", settingsState.language);
  });
}

if (deleteLoginButton) {
  deleteLoginButton.addEventListener("click", () => {
    void deleteSavedLoginDetails();
  });
}

// ── Advanced depot / older-build picker ──────────────────────────────────
// Off by default: nothing here applies unless the user opens the picker and
// checks depots. The selection belongs to one AppID and is consumed by the
// next "Add to Queue".
const advancedState = {
  appId: "",
  depots: [], // from list_app_depots
  selected: new Map(), // depotId -> manifestId ("" = current)
  buildIdOverride: "",
};

const resetAdvancedState = () => {
  advancedState.appId = "";
  advancedState.depots = [];
  advancedState.selected = new Map();
  advancedState.buildIdOverride = "";
  syncAdvancedSummary();
};

const getAdvancedSelection = () => ({
  depotSelection: Array.from(advancedState.selected, ([depotId, manifestId]) => ({
    depotId,
    manifestId: manifestId.trim(),
  })),
  buildIdOverride: advancedState.buildIdOverride.trim(),
});

const syncAdvancedSummary = () => {
  if (!advancedSummary) {
    return;
  }
  const count = advancedState.selected.size;
  if (count === 0) {
    advancedSummary.textContent = "";
    return;
  }
  const pinned = Array.from(advancedState.selected.values()).some((m) => m.trim());
  advancedSummary.textContent = t(pinned ? "advanced.summaryPinned" : "advanced.summaryDepots", {
    count,
  });
};

// Returns an error message, or "" when the selection is usable. Mirrors the
// backend rule: once any manifest is pinned, every checked depot needs one.
const validateAdvancedSelection = () => {
  const entries = Array.from(advancedState.selected.values()).map((m) => m.trim());
  if (entries.some((m) => m && !/^\d+$/.test(m))) {
    return t("advanced.errorManifestNumeric");
  }
  if (entries.some((m) => m) && entries.some((m) => !m)) {
    return t("advanced.errorManifestAll");
  }
  const build = advancedState.buildIdOverride.trim();
  if (build && !/^\d+$/.test(build)) {
    return t("advanced.errorBuildNumeric");
  }
  return "";
};

const describeDepot = (depot) => {
  const tags = [];
  if (depot.shared) tags.push(t("advanced.tagShared"));
  if (depot.dlcAppid) tags.push(t("advanced.tagDlc"));
  if (depot.oslist) tags.push(depot.oslist);
  if (depot.osarch) tags.push(`${depot.osarch}-bit`);
  if (depot.language) tags.push(depot.language);
  if (depot.realm && depot.realm !== "steamglobal") tags.push(depot.realm);
  return tags.join(" · ");
};

const renderAdvancedDepots = () => {
  if (!advancedDepotList) {
    return;
  }
  advancedDepotList.textContent = "";
  advancedState.depots.forEach((depot) => {
    const row = document.createElement("label");
    row.className = "advanced-depot";

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = advancedState.selected.has(depot.depotId);

    const info = document.createElement("span");
    info.className = "advanced-depot-info";
    info.textContent = `${depot.depotId}  ${depot.name || ""}`;
    info.title = depot.publicManifest
      ? t("advanced.currentManifest", { manifest: depot.publicManifest })
      : "";
    const tags = document.createElement("span");
    tags.className = "advanced-depot-tags";
    tags.textContent = describeDepot(depot);
    info.appendChild(tags);

    const manifest = document.createElement("input");
    manifest.type = "text";
    manifest.inputMode = "numeric";
    manifest.className = "advanced-depot-manifest";
    manifest.placeholder = t("advanced.manifestPlaceholder");
    manifest.value = advancedState.selected.get(depot.depotId) || "";
    manifest.disabled = !checkbox.checked;

    checkbox.addEventListener("change", () => {
      if (checkbox.checked) {
        advancedState.selected.set(depot.depotId, manifest.value);
      } else {
        advancedState.selected.delete(depot.depotId);
      }
      manifest.disabled = !checkbox.checked;
      syncAdvancedSummary();
      setAdvancedError("");
    });
    manifest.addEventListener("input", () => {
      if (advancedState.selected.has(depot.depotId)) {
        advancedState.selected.set(depot.depotId, manifest.value);
        syncAdvancedSummary();
        setAdvancedError("");
      }
    });

    row.appendChild(checkbox);
    row.appendChild(info);
    row.appendChild(manifest);
    advancedDepotList.appendChild(row);
  });
};

const setAdvancedError = (message) => {
  if (advancedError) {
    advancedError.textContent = message || "";
  }
};

const openAdvancedPicker = async () => {
  const appId = appIdInput?.value?.trim() || "";
  if (!/^\d+$/.test(appId)) {
    window.alert(t("queue.appIdInvalid"));
    appIdInput?.focus();
    return;
  }
  if (advancedState.appId !== appId) {
    resetAdvancedState();
    advancedState.appId = appId;
  }
  if (advancedAppLabel) {
    advancedAppLabel.textContent = t("queue.appId", { appId });
  }
  if (advancedBuildInput) {
    advancedBuildInput.value = advancedState.buildIdOverride;
  }
  setAdvancedError("");
  advancedOverlay?.classList.add("active");

  if (advancedState.depots.length || !tauriInvoke) {
    renderAdvancedDepots();
    return;
  }
  if (advancedDepotList) {
    advancedDepotList.textContent = t("advanced.loading");
  }
  try {
    const depots = await tauriInvoke("list_app_depots", { appId });
    if (advancedState.appId !== appId) {
      return; // AppID changed while loading
    }
    advancedState.depots = Array.isArray(depots) ? depots : [];
    if (advancedState.depots.length === 0 && advancedDepotList) {
      advancedDepotList.textContent = t("advanced.noDepots");
      return;
    }
    renderAdvancedDepots();
  } catch (error) {
    if (advancedDepotList && advancedState.appId === appId) {
      advancedDepotList.textContent = t("advanced.loadFailed", { error });
    }
  }
};

const closeAdvancedPicker = () => {
  const error = validateAdvancedSelection();
  if (error) {
    setAdvancedError(error);
    return;
  }
  advancedOverlay?.classList.remove("active");
  syncAdvancedSummary();
};

if (advancedDepotsButton) {
  advancedDepotsButton.addEventListener("click", () => {
    void openAdvancedPicker();
  });
}
if (advancedDoneButton) {
  advancedDoneButton.addEventListener("click", closeAdvancedPicker);
}
if (advancedClearButton) {
  advancedClearButton.addEventListener("click", () => {
    advancedState.selected = new Map();
    advancedState.buildIdOverride = "";
    if (advancedBuildInput) {
      advancedBuildInput.value = "";
    }
    setAdvancedError("");
    renderAdvancedDepots();
    syncAdvancedSummary();
  });
}
if (advancedBuildInput) {
  advancedBuildInput.addEventListener("input", () => {
    advancedState.buildIdOverride = advancedBuildInput.value;
    setAdvancedError("");
  });
}
if (advancedSteamDbButton) {
  advancedSteamDbButton.addEventListener("click", () => {
    if (advancedState.appId && tauriInvoke) {
      void tauriInvoke("open_external_url", {
        url: `https://steamdb.info/app/${advancedState.appId}/depots/`,
      }).catch((error) => console.debug("[OmniPacker] Failed to open SteamDB:", error));
    }
  });
}
// A different AppID invalidates a selection made for the previous one.
if (appIdInput) {
  appIdInput.addEventListener("input", () => {
    if (advancedState.appId && appIdInput.value.trim() !== advancedState.appId) {
      resetAdvancedState();
    }
  });
}

// Escape dismisses the topmost dismissible modal. Ordered topmost-first so a
// confirm stacked over the template editor closes before the editor does.
// Job-bound prompts (output conflict, Steam Guard, QR) are deliberately left
// out: closing them by accident would stall or abandon a running job.
const ESCAPE_DISMISSIBLE_MODALS = [
  [templateGenericConfirmOverlay, () => closeGenericConfirm(false)],
  [advancedOverlay, () => closeAdvancedPicker()],
  [templateSaveOverlay, () => closeSaveProfileModal()],
  [templateModalOverlay, () => void closeTemplateEditor()],
  [settingsModalOverlay, () => closeSettingsModal()],
];

document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || event.defaultPrevented) {
    return;
  }
  for (const [overlay, close] of ESCAPE_DISMISSIBLE_MODALS) {
    if (overlay?.classList.contains("active")) {
      event.preventDefault();
      close();
      return;
    }
  }
});

// --- Update check (check-and-warn, not a self-updater) ---

// Latest UpdateInfo from the backend, kept so the banner buttons can act on it.
let latestUpdateInfo = null;

const showUpdateBanner = (info) => {
  if (!updateBanner || !updateBannerText) {
    return;
  }
  latestUpdateInfo = info;
  updateBannerText.textContent = t("update.available", { version: info.latest });
  updateBanner.hidden = false;
};

const hideUpdateBanner = () => {
  if (updateBanner) {
    updateBanner.hidden = true;
  }
};

// Debug helper: toggle the update banner from the devtools console without a
// real update being available, e.g. `__omniDebug.forceUpdateBanner(true)`.
// Used to reproduce banner-related layout bugs.
window.__omniDebug = window.__omniDebug || {};
window.__omniDebug.forceUpdateBanner = (show = true) => {
  if (show) {
    showUpdateBanner({ latest: "DEBUG", update_available: true });
  } else {
    hideUpdateBanner();
  }
};

// Runs the backend check. `silent` (startup) swallows everything and only shows
// the banner when an update is available and not skipped. Non-silent (manual
// settings button) also reports "up to date" / failure in the settings hint.
const runUpdateCheck = async (silent) => {
  if (!tauriInvoke) {
    return;
  }
  if (!silent && updateStatusLabel) {
    updateStatusLabel.textContent = t("update.checking");
  }
  try {
    const info = await tauriInvoke("check_for_update");
    if (!info?.update_available) {
      if (!silent && updateStatusLabel) {
        updateStatusLabel.textContent = t("update.upToDate");
      }
      return;
    }
    // On startup, respect a previously skipped version.
    if (silent && settingsState.skippedUpdateVersion === info.latest) {
      return;
    }
    if (!silent && updateStatusLabel) {
      updateStatusLabel.textContent = "";
    }
    showUpdateBanner(info);
  } catch (error) {
    // A failed check must never block or error-popup. Surface only on manual use.
    console.debug("[OmniPacker] Update check failed:", error);
    if (!silent && updateStatusLabel) {
      updateStatusLabel.textContent = t("update.checkFailed");
    }
  }
};

if (updateBannerDownload) {
  updateBannerDownload.addEventListener("click", () => {
    if (latestUpdateInfo?.url && tauriInvoke) {
      void tauriInvoke("open_external_url", { url: latestUpdateInfo.url }).catch(
        (error) => console.debug("[OmniPacker] Failed to open release page:", error),
      );
    }
  });
}

if (updateBannerSkip) {
  updateBannerSkip.addEventListener("click", () => {
    if (latestUpdateInfo?.latest) {
      settingsState.skippedUpdateVersion = latestUpdateInfo.latest;
      saveSettings();
    }
    hideUpdateBanner();
  });
}

if (updateBannerDismiss) {
  updateBannerDismiss.addEventListener("click", () => {
    // Session-only dismiss: no persistence, reappears next launch.
    hideUpdateBanner();
  });
}

if (checkUpdateButton) {
  checkUpdateButton.addEventListener("click", () => {
    void runUpdateCheck(false);
  });
}

// Load settings from localStorage on startup
loadSettings();
applySettingsToUI();
applyDefaultQrLogin();
// Compression password comes from the backend store (async); also migrates
// any password left in the legacy localStorage settings blob.
void initCompressionPasswordStore();
// Seed the profile library so jobs started without opening the editor can still
// resolve their selected profiles (built-ins + saved custom profiles).
void refreshProfileLibrary();
void loadSavedLoginDetails();

// Scale the fixed-size UI to fit the window, preserving proportions.
// Below the design size: apply a single uniform scale (so controls shrink
// evenly, no distortion) but expand the logical layout box to the window's
// aspect ratio so the layout reflows to fill it instead of leaving bars.
// At or above design size: let the layout flow naturally to fill the space.
const DESIGN_WIDTH = 1140;
const DESIGN_HEIGHT = 760;

function applyUiScale() {
  const scale = Math.min(
    window.innerWidth / DESIGN_WIDTH,
    window.innerHeight / DESIGN_HEIGHT,
  );

  const body = document.body;
  const root = document.documentElement;
  if (scale < 1) {
    // Small window: uniform scale down. The logical layout box is grown to
    // winW/scale x winH/scale so that, once scaled, it renders at exactly the
    // window size. The looser axis gains extra logical room (always >= design)
    // which the grid/flex layout fills, eliminating the letterbox bars.
    body.classList.add("fixed-layout");
    body.classList.remove("fluid-layout");
    root.style.setProperty("--ui-scale", String(scale));
    root.style.setProperty("--ui-width", `${window.innerWidth / scale}px`);
    root.style.setProperty("--ui-height", `${window.innerHeight / scale}px`);
  } else {
    // Large window: flow naturally
    body.classList.remove("fixed-layout");
    body.classList.add("fluid-layout");
    root.style.setProperty("--ui-scale", "1");
  }
}

window.addEventListener("resize", applyUiScale);
applyUiScale();

renderAll();

// Non-blocking update check on launch. Silently no-ops on network failure.
void runUpdateCheck(true);
