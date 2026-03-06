// OpenIDE Agent - Agentic Project Builder

const { invoke } = window.__TAURI__.core;
const { open: openDialog } = window.__TAURI__.dialog;

// ─── State ───────────────────────────────────────────────────────────
let currentPhase = 'setup';
let previousPhase = null;
let config = {
    apiUrl: '',
    apiKey: '',
    model: '',
    provider: 'custom',
};
let project = {
    name: '',
    path: '',
    description: '',
};
let qaContext = '';
let isProcessing = false;
let lastRunError = '';
let fixAttempts = 0;
let editMode = false;
let projectAnalysis = '';
let lastEditRequest = '';
let editReadDepth = 0;
const MAX_READ_DEPTH = 3;
const MAX_FIX_ATTEMPTS = 5;

// ─── Provider Endpoints ──────────────────────────────────────────────
const PROVIDER_ENDPOINTS = {
    'custom': { url: '', chatPath: '/api/chat' },
    'ollama-local': { url: 'http://localhost:11434', chatPath: '/api/chat' },
    'together': { url: 'https://api.together.xyz', chatPath: '/v1/chat/completions' },
    'openrouter': { url: 'https://openrouter.ai/api', chatPath: '/v1/chat/completions' },
    'groq': { url: 'https://api.groq.com/openai', chatPath: '/v1/chat/completions' },
    'fireworks': { url: 'https://api.fireworks.ai/inference', chatPath: '/v1/chat/completions' },
    'deepinfra': { url: 'https://api.deepinfra.com', chatPath: '/v1/openai/chat/completions' },
    'openai': { url: 'https://api.openai.com', chatPath: '/v1/chat/completions' },
    'anthropic': { url: 'https://api.anthropic.com', chatPath: '/v1/messages' },
};

// ─── System Prompts ──────────────────────────────────────────────────
const SYSTEM_PROMPTS = {
    qa: `You are an expert software architect and project planner. The user wants to build a project. Your job is to ask detailed questions to understand exactly what they need. Ask about:
- Technology stack preferences
- Key features and requirements
- Database needs
- Authentication requirements
- UI/UX preferences
- Deployment targets
- Any specific libraries or frameworks

Ask ONE question at a time. Be concise. When you feel you have enough information, say exactly: [READY_TO_PLAN]`,

    plan: `You are an expert software architect. Based on the conversation so far, create a detailed build plan for the project. Output ONLY a JSON array of steps in this exact format:
[
  {"id": 1, "description": "Create project directory structure", "file_path": null},
  {"id": 2, "description": "Create package.json", "file_path": "package.json"},
  {"id": 3, "description": "Create main server file", "file_path": "src/index.js"}
]
Each step should be a file to create or a command to run. Include file_path for file creation steps, null for command steps. Output ONLY the JSON array, nothing else.`,

    build: `You are an expert programmer. You are building a project step by step. For each step, you will be given the step description and file path. Generate ONLY the file content - no explanations, no markdown code blocks, just the raw file content. If the step is about running a command (no file_path), output the shell command to run prefixed with CMD: (e.g. "CMD: npm install").`,

    edit: `You are an expert software engineer editing an existing project. You have access to the project's file structure and can read files.

When the user asks you to make changes, fix bugs, or add features, respond with:
1. A brief explanation of what you'll do
2. The actual changes using these EXACT formats:

To create or overwrite a file:
FILE:path/to/file
<file content here>
END_FILE

To run a shell command:
CMD:command here

To read a file before editing (if you need to see its contents):
READ:path/to/file

You can output multiple FILE:, CMD:, and READ: blocks in a single response.
Always use relative paths from the project root.
When editing existing files, output the COMPLETE new file content, not just the changes.
Think step by step: first understand the codebase, then make targeted changes.`
};

// ─── Initialization ──────────────────────────────────────────────────
document.addEventListener('DOMContentLoaded', () => {
    loadSavedConfig();
    initSetupPhase();
    initDescribePhase();
    initQAPhase();
    initPlanPhase();
    initBuildPhase();
    initRunPhase();
    initEditPhase();
    initSettings();
    initTheme();
    initHeader();
    initBottomPanel();
    initFileEditor();
});

function loadSavedConfig() {
    config.apiUrl = localStorage.getItem('apiUrl') || '';
    config.apiKey = localStorage.getItem('apiKey') || '';
    config.model = localStorage.getItem('model') || '';
    config.provider = localStorage.getItem('provider') || 'custom';
    
    document.getElementById('setupApiUrl').value = config.apiUrl;
    document.getElementById('setupApiKey').value = config.apiKey;
    document.getElementById('setupModel').value = config.model;
    document.getElementById('setupProvider').value = config.provider;
    
    updateModelInfo();
}

function saveConfig() {
    localStorage.setItem('apiUrl', config.apiUrl);
    localStorage.setItem('apiKey', config.apiKey);
    localStorage.setItem('model', config.model);
    localStorage.setItem('provider', config.provider);
    updateModelInfo();
}

function updateModelInfo() {
    const info = config.model ? `Model: ${config.model}` : 'Model: not configured';
    document.getElementById('modelInfo').textContent = info;
}

// ─── Phase Management ────────────────────────────────────────────────
const PHASES = ['setup', 'describe', 'qa', 'plan', 'build', 'run'];

function switchPhase(phase) {
    // Hide all phase views
    document.querySelectorAll('.phase-view').forEach(v => v.classList.remove('active'));
    
    // Show target phase
    const el = document.getElementById(`${phase}Phase`);
    if (el) el.classList.add('active');
    
    // Handle edit mode sidebar
    const editPhaseItem = document.querySelector('.phase-item[data-phase="edit"]');
    const newProjectPhases = document.querySelectorAll('.phase-item:not([data-phase="edit"])');
    
    if (phase === 'edit') {
        // Edit mode: hide new-project pipeline, show edit item
        newProjectPhases.forEach(item => item.style.display = 'none');
        editPhaseItem.style.display = 'flex';
        editPhaseItem.classList.add('active');
    } else {
        // Normal mode: show pipeline, hide edit item
        newProjectPhases.forEach(item => item.style.display = '');
        editPhaseItem.style.display = 'none';
        
        // Update sidebar step indicators
        document.querySelectorAll('.phase-item').forEach(item => {
            const p = item.dataset.phase;
            item.classList.remove('active', 'completed');
            
            const pIdx = PHASES.indexOf(p);
            const cIdx = PHASES.indexOf(phase);
            
            if (p === phase) {
                item.classList.add('active');
            } else if (pIdx >= 0 && cIdx >= 0 && pIdx < cIdx) {
                item.classList.add('completed');
            }
        });
    }
    
    previousPhase = currentPhase;
    currentPhase = phase;
    
    // Show/hide sidebar panels based on phase
    document.getElementById('fileTreePanel').style.display = 
        (phase === 'build' || phase === 'run' || phase === 'edit') ? 'block' : 'none';
    document.getElementById('planPanel').style.display = 
        (phase === 'build') ? 'block' : 'none';
}

// ─── Setup Phase ─────────────────────────────────────────────────────
function initSetupPhase() {
    const preset = document.getElementById('setupModelPreset');
    const modelInput = document.getElementById('setupModel');
    const providerSelect = document.getElementById('setupProvider');
    const apiUrlInput = document.getElementById('setupApiUrl');
    
    // Provider selection auto-fills API URL
    providerSelect.addEventListener('change', (e) => {
        const provider = PROVIDER_ENDPOINTS[e.target.value];
        if (provider && provider.url) {
            apiUrlInput.value = provider.url;
        }
        // Clear test result
        const result = document.getElementById('apiTestResult');
        result.textContent = '';
        result.className = 'api-test-result';
    });
    
    // Model preset selection
    preset.addEventListener('change', (e) => {
        if (e.target.value) modelInput.value = e.target.value;
    });
    
    modelInput.addEventListener('input', () => {
        // Try to match preset
        const allOptions = preset.querySelectorAll('option[value]');
        let found = false;
        allOptions.forEach(opt => {
            if (opt.value === modelInput.value) { preset.value = opt.value; found = true; }
        });
        if (!found) preset.value = '';
    });
    
    // Test API Connection button
    document.getElementById('testApiBtn').addEventListener('click', async () => {
        const apiUrl = apiUrlInput.value.trim();
        const apiKey = document.getElementById('setupApiKey').value.trim();
        const model = modelInput.value.trim();
        const resultEl = document.getElementById('apiTestResult');
        
        if (!apiUrl) {
            resultEl.textContent = 'Please enter an API URL first';
            resultEl.className = 'api-test-result error';
            return;
        }
        
        resultEl.textContent = 'Testing connection...';
        resultEl.className = 'api-test-result loading';
        
        try {
            const provider = providerSelect.value;
            const testResult = await invoke('agent_test_api', {
                apiUrl: apiUrl,
                apiKey: apiKey,
                model: model || 'test',
                provider: provider,
            });
            resultEl.textContent = testResult;
            resultEl.className = 'api-test-result success';
        } catch (e) {
            resultEl.textContent = 'Failed: ' + e;
            resultEl.className = 'api-test-result error';
        }
    });
    
    // Connect & Continue
    document.getElementById('setupNextBtn').addEventListener('click', async () => {
        const apiUrl = apiUrlInput.value.trim();
        const apiKey = document.getElementById('setupApiKey').value.trim();
        const model = modelInput.value.trim();
        const provider = providerSelect.value;
        
        if (!apiUrl || !model) {
            alert('Please fill in API URL and Model');
            return;
        }
        
        config.apiUrl = apiUrl;
        config.apiKey = apiKey;
        config.model = model;
        config.provider = provider;
        saveConfig();
        
        setStatus('Connecting...');
        
        try {
            await invoke('agent_reset');
            await invoke('agent_chat', {
                apiUrl: config.apiUrl,
                apiKey: config.apiKey,
                model: config.model,
                provider: config.provider,
                message: 'Hello, respond with just "OK" to confirm connection.',
                systemPrompt: 'You are a helpful assistant. Respond with just "OK".',
            });
            setStatus('Connected!');
            switchPhase('describe');
        } catch (e) {
            setStatus('Connection failed');
            alert('Failed to connect: ' + e);
        }
    });
}

// ─── Describe Phase ──────────────────────────────────────────────────
function initDescribePhase() {
    document.getElementById('browsePath').addEventListener('click', async () => {
        try {
            const selected = await openDialog({
                directory: true,
                multiple: false,
                title: 'Select Project Location'
            });
            if (selected) {
                document.getElementById('projectPath').value = selected;
            }
        } catch (e) {
            console.error('Dialog error:', e);
        }
    });
    
    // Open Existing Project button
    document.getElementById('openExistingBtn').addEventListener('click', async () => {
        try {
            const selected = await openDialog({
                directory: true,
                multiple: false,
                title: 'Select Existing Project Folder'
            });
            if (selected) {
                // Extract project name from folder path
                const parts = selected.replace(/\/+$/, '').split('/');
                project.name = parts[parts.length - 1];
                project.path = selected;
                project.description = '';
                editMode = true;
                
                await invoke('agent_set_project', { path: project.path, description: 'Existing project - edit mode' });
                
                // Switch to edit mode
                await startEditMode();
            }
        } catch (e) {
            console.error('Dialog error:', e);
        }
    });
    
    document.getElementById('describeNextBtn').addEventListener('click', async () => {
        const name = document.getElementById('projectName').value.trim();
        const path = document.getElementById('projectPath').value.trim();
        const desc = document.getElementById('projectDescription').value.trim();
        
        if (!name || !path || !desc) {
            alert('Please fill in all fields');
            return;
        }
        
        project.name = name;
        project.path = path.endsWith('/') ? path + name : path + '/' + name;
        project.description = desc;
        
        // Save project info to backend
        await invoke('agent_set_project', { path: project.path, description: project.description });
        
        // Reset agent for fresh Q&A
        await invoke('agent_reset');
        await invoke('agent_set_phase', { phase: 'qa' });
        
        switchPhase('qa');
        
        // Start Q&A with the agent
        setStatus('Agent is analyzing your project...');
        addQAMessage('system', `Project: ${project.name}\nLocation: ${project.path}`);
        
        try {
            const response = await invoke('agent_chat', {
                apiUrl: config.apiUrl,
                apiKey: config.apiKey,
                model: config.model,
                provider: config.provider,
                message: `I want to build a project called "${project.name}". Here's what I need:\n\n${project.description}\n\nPlease ask me detailed questions to understand my requirements better. Ask one question at a time.`,
                systemPrompt: SYSTEM_PROMPTS.qa,
            });
            
            addQAMessage('assistant', response);
            setStatus('Ready - answer the agent\'s questions');
        } catch (e) {
            addQAMessage('system', 'Error: ' + e);
            setStatus('Error');
        }
    });
}

// ─── Q&A Phase ───────────────────────────────────────────────────────
function initQAPhase() {
    const input = document.getElementById('qaInput');
    const sendBtn = document.getElementById('qaSendBtn');
    
    sendBtn.addEventListener('click', () => sendQAMessage());
    input.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendQAMessage();
        }
    });
    
    input.addEventListener('input', () => {
        input.style.height = 'auto';
        input.style.height = Math.min(input.scrollHeight, 120) + 'px';
    });
    
    document.getElementById('qaFinishBtn').addEventListener('click', () => {
        startPlanPhase();
    });
}

async function sendQAMessage() {
    if (isProcessing) return;
    
    const input = document.getElementById('qaInput');
    const message = input.value.trim();
    if (!message) return;
    
    addQAMessage('user', message);
    input.value = '';
    input.style.height = 'auto';
    
    isProcessing = true;
    setStatus('Agent is thinking...');
    addQAMessage('thinking', 'Thinking...');
    
    try {
        const response = await invoke('agent_chat', {
            apiUrl: config.apiUrl,
            apiKey: config.apiKey,
            model: config.model,
            provider: config.provider,
            message: message,
            systemPrompt: null,
        });
        
        removeThinking();
        addQAMessage('assistant', response);
        
        // Check if agent is ready to plan
        if (response.includes('[READY_TO_PLAN]')) {
            setStatus('Agent has enough info. Creating plan...');
            setTimeout(() => startPlanPhase(), 1500);
        } else {
            setStatus('Ready');
        }
    } catch (e) {
        removeThinking();
        addQAMessage('system', 'Error: ' + e);
        setStatus('Error');
    }
    
    isProcessing = false;
}

function addQAMessage(role, content) {
    const container = document.getElementById('qaMessages');
    const div = document.createElement('div');
    div.className = `message ${role}`;
    div.textContent = content;
    container.appendChild(div);
    container.scrollTop = container.scrollHeight;
}

function removeThinking() {
    const thinking = document.querySelector('#qaMessages .message.thinking');
    if (thinking) thinking.remove();
}

// ─── Plan Phase ──────────────────────────────────────────────────────
function initPlanPhase() {
    document.getElementById('planApproveBtn').addEventListener('click', () => {
        startBuildPhase();
    });
    
    document.getElementById('planReviseBtn').addEventListener('click', () => {
        document.getElementById('planRevisionArea').style.display = 'block';
    });
    
    document.getElementById('planRevisionSendBtn').addEventListener('click', async () => {
        const revision = document.getElementById('planRevisionInput').value.trim();
        if (!revision) return;
        
        setStatus('Revising plan...');
        document.getElementById('planRevisionInput').value = '';
        document.getElementById('planRevisionArea').style.display = 'none';
        
        try {
            const response = await invoke('agent_chat', {
                apiUrl: config.apiUrl,
                apiKey: config.apiKey,
                model: config.model,
                provider: config.provider,
                message: `Please revise the plan based on this feedback: ${revision}\n\nOutput the revised plan as a JSON array in the same format.`,
                systemPrompt: null,
            });
            
            parsePlan(response);
            setStatus('Plan revised');
        } catch (e) {
            alert('Failed to revise: ' + e);
            setStatus('Error');
        }
    });
}

async function startPlanPhase() {
    switchPhase('plan');
    setStatus('Creating build plan...');
    document.getElementById('planReview').textContent = 'Generating plan...';
    
    try {
        await invoke('agent_reset');
        
        const response = await invoke('agent_chat', {
            apiUrl: config.apiUrl,
            apiKey: config.apiKey,
            model: config.model,
            provider: config.provider,
            message: `Create a detailed build plan for this project:\n\nProject: ${project.name}\nDescription: ${project.description}\n\n${qaContext}\n\nOutput ONLY a JSON array of build steps.`,
            systemPrompt: SYSTEM_PROMPTS.plan,
        });
        
        parsePlan(response);
        setStatus('Review the plan');
    } catch (e) {
        document.getElementById('planReview').textContent = 'Error generating plan: ' + e;
        setStatus('Error');
    }
}

function parsePlan(response) {
    let planSteps = [];
    
    // Try to extract JSON from response
    try {
        // Find JSON array in response
        const match = response.match(/\[[\s\S]*\]/);
        if (match) {
            planSteps = JSON.parse(match[0]);
        } else {
            planSteps = JSON.parse(response);
        }
    } catch (e) {
        document.getElementById('planReview').textContent = response;
        return;
    }
    
    // Display plan
    let planHtml = '';
    planSteps.forEach((step, i) => {
        step.id = i + 1;
        step.status = 'pending';
        const icon = step.file_path ? '\u{1F4C4}' : '\u{1F4BB}';
        planHtml += `${icon} Step ${step.id}: ${step.description}`;
        if (step.file_path) planHtml += `\n   \u2192 ${step.file_path}`;
        planHtml += '\n\n';
    });
    
    document.getElementById('planReview').textContent = planHtml;
    
    // Save plan
    window._buildPlan = planSteps;
    invoke('agent_set_plan', { plan: planSteps });
}

// ─── Build Phase ─────────────────────────────────────────────────────
function initBuildPhase() {
    // Build phase is automated
}

async function startBuildPhase() {
    switchPhase('build');
    await invoke('agent_set_phase', { phase: 'build' });
    
    const plan = window._buildPlan || [];
    if (plan.length === 0) {
        addBuildLog('error', 'No build plan found!');
        return;
    }
    
    // Create project directory
    addBuildLog('info', `Creating project: ${project.path}`);
    try {
        await invoke('agent_create_dir', { path: project.path });
        addBuildLog('success', 'Project directory created');
    } catch (e) {
        addBuildLog('error', 'Failed to create project dir: ' + e);
        return;
    }
    
    // Show plan in sidebar
    renderSidebarPlan(plan);
    
    // Reset conversation for build phase
    await invoke('agent_reset');
    
    // Execute each step
    for (let i = 0; i < plan.length; i++) {
        const step = plan[i];
        const progress = Math.round(((i + 1) / plan.length) * 100);
        
        updateProgress(progress);
        updateSidebarStep(step.id, 'running');
        addBuildLog('info', `Step ${step.id}/${plan.length}: ${step.description}`);
        setStatus(`Building... ${progress}%`);
        
        try {
            if (step.file_path) {
                // Generate file content
                const content = await invoke('agent_chat', {
                    apiUrl: config.apiUrl,
                    apiKey: config.apiKey,
                    model: config.model,
                    provider: config.provider,
                    message: `Generate the content for: ${step.description}\nFile: ${step.file_path}\nProject: ${project.name} - ${project.description}\n\nOutput ONLY the raw file content, no markdown, no explanations.`,
                    systemPrompt: SYSTEM_PROMPTS.build,
                });
                
                // Clean content (remove markdown code blocks if any)
                let cleanContent = content;
                const codeBlockMatch = content.match(/```[\w]*\n([\s\S]*?)```/);
                if (codeBlockMatch) {
                    cleanContent = codeBlockMatch[1];
                }
                
                // Strip CMD: prefix if present  
                if (cleanContent.trim().startsWith('CMD:')) {
                    const cmd = cleanContent.trim().substring(4).trim();
                    addBuildLog('info', `Running: ${cmd}`);
                    const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
                    if (result.success) {
                        addBuildLog('success', result.stdout || 'Done');
                    } else {
                        addBuildLog('error', result.stderr || 'Command failed');
                    }
                } else {
                    const filePath = `${project.path}/${step.file_path}`;
                    await invoke('agent_create_file', { path: filePath, content: cleanContent });
                    addBuildLog('file', `Created: ${step.file_path}`);
                }
                
                updateSidebarStep(step.id, 'done');
                await invoke('agent_update_step', { stepId: step.id, status: 'done' });
                
            } else {
                // Command step
                const response = await invoke('agent_chat', {
                    apiUrl: config.apiUrl,
                    apiKey: config.apiKey,
                    model: config.model,
                    provider: config.provider,
                    message: `What command should I run for this step: ${step.description}\nProject directory: ${project.path}\nOutput ONLY the command, prefixed with CMD:`,
                    systemPrompt: SYSTEM_PROMPTS.build,
                });
                
                let cmd = response.trim();
                if (cmd.startsWith('CMD:')) cmd = cmd.substring(4).trim();
                
                if (cmd) {
                    addBuildLog('info', `Running: ${cmd}`);
                    const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
                    if (result.stdout) addBuildLog('success', result.stdout.substring(0, 500));
                    if (result.stderr && !result.success) addBuildLog('error', result.stderr.substring(0, 500));
                }
                
                updateSidebarStep(step.id, 'done');
                await invoke('agent_update_step', { stepId: step.id, status: 'done' });
            }
        } catch (e) {
            addBuildLog('error', `Failed: ${e}`);
            updateSidebarStep(step.id, 'error');
            await invoke('agent_update_step', { stepId: step.id, status: 'error' });
        }
        
        // Reset conversation to avoid context overflow
        if (i > 0 && i % 5 === 0) {
            await invoke('agent_reset');
        }
    }
    
    updateProgress(100);
    addBuildLog('success', 'Build complete!');
    setStatus('Build complete!');
    
    // Refresh file tree
    await refreshFileTree();
    
    // Move to run phase after short delay
    setTimeout(() => switchPhase('run'), 1500);
}

function addBuildLog(type, text) {
    const log = document.getElementById('buildLog');
    const entry = document.createElement('div');
    entry.className = `log-entry ${type}`;
    const prefix = { success: '\u2713', error: '\u2717', info: '\u25B6', file: '\u{1F4C4}', system: '\u25CB' }[type] || '';
    entry.textContent = `${prefix} ${text}`;
    log.appendChild(entry);
    log.scrollTop = log.scrollHeight;
}

function updateProgress(pct) {
    document.getElementById('progressFill').style.width = pct + '%';
    document.getElementById('progressText').textContent = pct + '%';
}

function renderSidebarPlan(plan) {
    const container = document.getElementById('planSteps');
    container.innerHTML = plan.map(s => `
        <div class="plan-step-item" data-step="${s.id}">
            <div class="step-status"></div>
            <span>${s.description.substring(0, 30)}${s.description.length > 30 ? '...' : ''}</span>
        </div>
    `).join('');
}

function updateSidebarStep(id, status) {
    const el = document.querySelector(`.plan-step-item[data-step="${id}"]`);
    if (el) {
        el.classList.remove('running', 'done', 'error');
        el.classList.add(status);
    }
}

// ─── Run Phase ───────────────────────────────────────────────────────
function initRunPhase() {
    document.getElementById('runProjectBtn').addEventListener('click', () => runProject());
    
    document.getElementById('autoFixBtn').addEventListener('click', () => autoFixError());
    
    document.getElementById('openFolderBtn').addEventListener('click', async () => {
        try {
            await invoke('agent_run_command', { 
                command: `open "${project.path}"`, 
                cwd: project.path 
            });
        } catch (e) {
            alert('Could not open folder: ' + e);
        }
    });
    
    document.getElementById('newProjectStartBtn').addEventListener('click', async () => {
        await invoke('agent_reset');
        document.getElementById('qaMessages').innerHTML = '';
        document.getElementById('buildLog').innerHTML = '';
        document.getElementById('terminalOutput').innerHTML = '';
        document.getElementById('planReview').textContent = '';
        document.getElementById('fileTree').innerHTML = '';
        document.getElementById('errorFixBar').style.display = 'none';
        updateProgress(0);
        lastRunError = '';
        fixAttempts = 0;
        switchPhase('describe');
    });
}

async function runProject() {
    const terminal = document.getElementById('terminalOutput');
    terminal.innerHTML = '<div class="terminal-line info">Starting project...</div>';
    document.getElementById('errorFixBar').style.display = 'none';
    lastRunError = '';
    
    setStatus('Running project...');
    
    try {
        let fileList = [];
        try {
            fileList = await invoke('agent_list_files', { path: project.path });
        } catch (e) {
            console.warn('Could not list files:', e);
        }
        
        let cmd = detectRunCommand(fileList);
        
        if (!cmd) {
            await invoke('agent_reset');
            const response = await invoke('agent_chat', {
                apiUrl: config.apiUrl,
                apiKey: config.apiKey,
                model: config.model,
                provider: config.provider,
                message: `What is the single shell command to run/start this project?\n\nProject: ${project.name}\nDescription: ${project.description}\nProject directory: ${project.path}\nFiles in project:\n${fileList.join('\n')}\n\nIMPORTANT: Output ONLY the shell command. No explanation. No markdown. Just the command.`,
                systemPrompt: 'You output only shell commands. No explanation, no markdown, no code blocks. Just the raw command. For Python projects use python3. Never suggest cargo run unless there is a Cargo.toml.',
            });
            
            cmd = response.trim();
            if (cmd.startsWith('CMD:')) cmd = cmd.substring(4).trim();
            cmd = cmd.replace(/```[\w]*\n?/g, '').replace(/```/g, '').trim();
            cmd = cmd.split('\n')[0].trim();
        }
        
        addTerminalLine('info', `$ ${cmd}`);
        
        const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
        
        if (result.stdout) {
            result.stdout.split('\n').forEach(line => addTerminalLine('', line));
        }
        if (result.stderr) {
            result.stderr.split('\n').forEach(line => addTerminalLine('error', line));
        }
        
        if (!result.success) {
            lastRunError = (result.stderr || result.stdout || 'Unknown error').trim();
            document.getElementById('errorFixBar').style.display = 'flex';
            document.getElementById('fixStatus').textContent = `Attempt ${fixAttempts}/${MAX_FIX_ATTEMPTS}`;
            document.getElementById('fixStatus').className = 'fix-status';
            setStatus('Run failed - click Auto-Fix to let agent diagnose');
        } else {
            setStatus('Project running successfully!');
            document.getElementById('errorFixBar').style.display = 'none';
        }
    } catch (e) {
        addTerminalLine('error', 'Error: ' + e);
        lastRunError = String(e);
        document.getElementById('errorFixBar').style.display = 'flex';
        setStatus('Error');
    }
}

async function autoFixError() {
    if (!lastRunError || fixAttempts >= MAX_FIX_ATTEMPTS) {
        if (fixAttempts >= MAX_FIX_ATTEMPTS) {
            document.getElementById('fixStatus').textContent = 'Max attempts reached. Please fix manually.';
            document.getElementById('fixStatus').className = 'fix-status error';
        }
        return;
    }
    
    fixAttempts++;
    const fixStatusEl = document.getElementById('fixStatus');
    fixStatusEl.textContent = `Fixing... (attempt ${fixAttempts}/${MAX_FIX_ATTEMPTS})`;
    fixStatusEl.className = 'fix-status fixing';
    setStatus('Agent is diagnosing the error...');
    
    try {
        // Get current file list
        let fileList = [];
        try {
            fileList = await invoke('agent_list_files', { path: project.path });
        } catch (e) { /* ignore */ }
        
        // Read key source files so agent sees current state
        let currentFiles = '';
        const sourceFiles = fileList.filter(f => 
            ['.py','.js','.ts','.rs','.go','.java','.rb','.json','.toml','.yaml','.yml']
            .some(ext => f.endsWith(ext)) && !f.includes('node_modules') && !f.includes('.git')
        ).slice(0, 6);
        for (const f of sourceFiles) {
            try {
                const content = await invoke('agent_read_file', { path: `${project.path}/${f}` });
                if (content.length < 2000) {
                    currentFiles += `\n--- ${f} ---\n${content}\n`;
                }
            } catch (e) { /* skip */ }
        }
        
        let promptMessage;
        if (fixAttempts === 1) {
            // First attempt: reset and give full context
            await invoke('agent_reset');
            promptMessage = `My project failed to run. Please diagnose and fix the error.

Project: ${project.name}
Description: ${project.description}
Project directory: ${project.path}
Files in project:
${fileList.join('\n')}

Current file contents:${currentFiles}

ERROR:
${lastRunError.substring(0, 2000)}

Respond with a fix. Use EXACTLY one of these formats per action (you can do multiple):
- To create/overwrite a file: FILE:path/to/file followed by the content on next lines, ended with END_FILE
- To run a command: CMD:command_here

Example:
FILE:main.py
print("hello world")
END_FILE
CMD:pip install flask`;
        } else {
            // Subsequent attempts: DON'T reset, tell agent previous fix failed
            promptMessage = `Your previous fix did NOT work. The project still fails with this error (attempt ${fixAttempts}/${MAX_FIX_ATTEMPTS}):

ERROR:
${lastRunError.substring(0, 2000)}

Current file contents after your last changes:${currentFiles}

Try a DIFFERENT approach this time. The previous fix was wrong or incomplete. Think carefully about the root cause.
Use FILE:/END_FILE and CMD: format for your fix.`;
        }
        
        const response = await invoke('agent_chat', {
            apiUrl: config.apiUrl,
            apiKey: config.apiKey,
            model: config.model,
            provider: config.provider,
            message: promptMessage,
            systemPrompt: fixAttempts === 1 ? `You are an expert debugger. Analyze the error and fix it. Output file contents and commands using the FILE:/END_FILE and CMD: format. Include a brief explanation of what went wrong.` : null,
        });
        
        addTerminalLine('info', '--- Agent Fix Response ---');
        
        // Parse and execute fix actions
        const lines = response.split('\n');
        let i = 0;
        let fixApplied = false;
        
        while (i < lines.length) {
            const line = lines[i].trim();
            
            if (line.startsWith('FILE:')) {
                const filePath = line.substring(5).trim();
                let content = '';
                i++;
                while (i < lines.length && lines[i].trim() !== 'END_FILE') {
                    content += (content ? '\n' : '') + lines[i];
                    i++;
                }
                i++; // skip END_FILE
                
                const fullPath = filePath.startsWith('/') ? filePath : `${project.path}/${filePath}`;
                try {
                    await invoke('agent_create_file', { path: fullPath, content: content });
                    addTerminalLine('info', `Fixed: ${filePath}`);
                    fixApplied = true;
                } catch (e) {
                    addTerminalLine('error', `Failed to write ${filePath}: ${e}`);
                }
            } else if (line.startsWith('CMD:')) {
                const cmd = line.substring(4).trim();
                if (cmd) {
                    addTerminalLine('info', `$ ${cmd}`);
                    try {
                        const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
                        if (result.stdout) addTerminalLine('', result.stdout.substring(0, 500));
                        if (result.stderr && !result.success) addTerminalLine('error', result.stderr.substring(0, 500));
                        fixApplied = true;
                    } catch (e) {
                        addTerminalLine('error', `Command failed: ${e}`);
                    }
                }
                i++;
            } else if (line.startsWith('```')) {
                // Skip markdown code blocks
                i++;
            } else {
                i++;
            }
        }
        
        if (fixApplied) {
            fixStatusEl.textContent = 'Fix applied! Re-running...';
            fixStatusEl.className = 'fix-status fixed';
            addTerminalLine('info', '--- Re-running project ---');
            
            // Refresh file tree
            await refreshFileTree();
            
            // Re-run after a short delay
            setTimeout(() => runProject(), 1000);
        } else {
            fixStatusEl.textContent = 'Agent could not determine a fix. Try again or fix manually.';
            fixStatusEl.className = 'fix-status';
            setStatus('Auto-fix inconclusive');
        }
    } catch (e) {
        fixStatusEl.textContent = 'Fix failed: ' + e;
        fixStatusEl.className = 'fix-status error';
        setStatus('Auto-fix error');
    }
}

function addTerminalLine(type, text) {
    const terminal = document.getElementById('terminalOutput');
    const line = document.createElement('div');
    line.className = `terminal-line ${type}`;
    line.textContent = text;
    terminal.appendChild(line);
    terminal.scrollTop = terminal.scrollHeight;
}

async function refreshFileTree() {
    try {
        const files = await invoke('agent_list_files', { path: project.path });
        const tree = document.getElementById('fileTree');
        tree.innerHTML = files.map(f => 
            `<div class="file-tree-item" data-file="${f}" title="${f}">\u{1F4C4} ${f}</div>`
        ).join('');
        document.getElementById('fileTreePanel').style.display = 'block';
    } catch (e) {
        console.error('Failed to list files:', e);
    }
}

// ─── Edit Phase ──────────────────────────────────────────────────────
async function startEditMode() {
    switchPhase('edit');
    setStatus('Analyzing project...');
    
    document.getElementById('editMessages').innerHTML = '';
    document.getElementById('editProjectInfo').textContent = `${project.name} — ${project.path}`;
    
    addEditMessage('system', `Opening project: ${project.name}\nPath: ${project.path}`);
    addEditMessage('system', 'Analyzing project structure...');
    
    try {
        // Get file list
        const files = await invoke('agent_list_files', { path: project.path });
        await refreshFileTree();
        
        // Read key files to understand the project (max 10 files, prioritize config/entry files)
        const keyFiles = identifyKeyFiles(files);
        let fileContents = '';
        
        for (const file of keyFiles.slice(0, 8)) {
            try {
                const content = await invoke('agent_read_file', { path: `${project.path}/${file}` });
                if (content.length < 3000) {
                    fileContents += `\n--- ${file} ---\n${content}\n`;
                } else {
                    fileContents += `\n--- ${file} (truncated) ---\n${content.substring(0, 2000)}\n...(${content.length} chars total)\n`;
                }
            } catch (e) { /* skip unreadable files */ }
        }
        
        projectAnalysis = `Project: ${project.name}\nPath: ${project.path}\n\nFiles (${files.length} total):\n${files.join('\n')}\n\nKey file contents:${fileContents}`;
        
        // Initialize agent with project context
        await invoke('agent_reset');
        const response = await invoke('agent_chat', {
            apiUrl: config.apiUrl,
            apiKey: config.apiKey,
            model: config.model,
            provider: config.provider,
            message: `I'm opening an existing project for editing. Here's the project structure and key files:\n\n${projectAnalysis}\n\nPlease give me a brief summary of what this project is (tech stack, purpose, structure). Then ask what I'd like to change or fix.`,
            systemPrompt: SYSTEM_PROMPTS.edit,
        });
        
        addEditMessage('analysis', response);
        setStatus('Ready — describe your edit request');
    } catch (e) {
        addEditMessage('system', 'Error analyzing project: ' + e);
        setStatus('Error');
    }
}

function identifyKeyFiles(files) {
    const priority = [
        'package.json', 'Cargo.toml', 'requirements.txt', 'setup.py', 'pyproject.toml',
        'go.mod', 'pom.xml', 'build.gradle', 'Gemfile', 'Makefile', 'Dockerfile',
        'README.md', 'readme.md', '.env.example',
        'main.py', 'app.py', 'index.js', 'server.js', 'app.js', 'main.go',
        'main.rs', 'lib.rs', 'index.ts', 'App.tsx', 'App.vue', 'App.svelte',
        'manage.py', 'config.py', 'settings.py',
    ];
    
    const result = [];
    
    // Add priority files first
    for (const pf of priority) {
        const match = files.find(f => f === pf || f.endsWith('/' + pf));
        if (match && !result.includes(match)) result.push(match);
    }
    
    // Add other small source files
    const sourceExts = ['.py', '.js', '.ts', '.rs', '.go', '.java', '.rb', '.vue', '.svelte', '.jsx', '.tsx'];
    for (const f of files) {
        if (result.length >= 12) break;
        if (sourceExts.some(ext => f.endsWith(ext)) && !result.includes(f)) {
            result.push(f);
        }
    }
    
    return result;
}

function initEditPhase() {
    const input = document.getElementById('editInput');
    const sendBtn = document.getElementById('editSendBtn');
    
    sendBtn.addEventListener('click', () => sendEditMessage());
    input.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendEditMessage();
        }
    });
    
    input.addEventListener('input', () => {
        input.style.height = 'auto';
        input.style.height = Math.min(input.scrollHeight, 150) + 'px';
    });
    
    // Run button in edit mode
    document.getElementById('editRunBtn').addEventListener('click', async () => {
        document.getElementById('editTerminalPanel').style.display = 'flex';
        const terminal = document.getElementById('editTerminalOutput');
        terminal.innerHTML = '<div class="terminal-line info">Running project...</div>';
        
        try {
            const files = await invoke('agent_list_files', { path: project.path });
            let cmd = detectRunCommand(files);
            
            if (!cmd) {
                cmd = 'echo "Could not detect run command"';
            }
            
            terminal.innerHTML += `<div class="terminal-line info">$ ${cmd}</div>`;
            const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
            
            if (result.stdout) {
                result.stdout.split('\n').forEach(line => {
                    terminal.innerHTML += `<div class="terminal-line">${escapeHtml(line)}</div>`;
                });
            }
            if (result.stderr) {
                result.stderr.split('\n').forEach(line => {
                    terminal.innerHTML += `<div class="terminal-line error">${escapeHtml(line)}</div>`;
                });
            }
            
            if (!result.success) {
                // Offer to auto-fix
                addEditMessage('system', `Run failed with error. You can ask me to fix it — just say "fix this error" or paste the error.`);
                lastRunError = (result.stderr || result.stdout || '').trim();
            }
            
            terminal.scrollTop = terminal.scrollHeight;
        } catch (e) {
            terminal.innerHTML += `<div class="terminal-line error">Error: ${escapeHtml(String(e))}</div>`;
        }
    });
    
    // Terminal close
    document.getElementById('editTerminalCloseBtn').addEventListener('click', () => {
        document.getElementById('editTerminalPanel').style.display = 'none';
    });
    
    // New project from edit mode
    document.getElementById('editNewBtn').addEventListener('click', async () => {
        editMode = false;
        await invoke('agent_reset');
        document.getElementById('editMessages').innerHTML = '';
        document.getElementById('editTerminalOutput').innerHTML = '';
        document.getElementById('editTerminalPanel').style.display = 'none';
        document.getElementById('fileTree').innerHTML = '';
        switchPhase('describe');
    });
}

async function sendEditMessage() {
    if (isProcessing) return;
    
    const input = document.getElementById('editInput');
    const message = input.value.trim();
    if (!message) return;
    
    addEditMessage('user', message);
    input.value = '';
    input.style.height = 'auto';
    lastEditRequest = message;
    editReadDepth = 0;
    
    isProcessing = true;
    setStatus('Agent is working...');
    addEditMessage('thinking', 'Thinking...');
    
    try {
        // Always include system prompt so agent remembers the FILE:/CMD: format
        const response = await invoke('agent_chat', {
            apiUrl: config.apiUrl,
            apiKey: config.apiKey,
            model: config.model,
            provider: config.provider,
            message: message,
            systemPrompt: SYSTEM_PROMPTS.edit,
        });
        
        removeEditThinking();
        
        // Process response: check for READ:, FILE:, CMD: actions
        await processEditResponse(response);
        
        setStatus('Ready');
    } catch (e) {
        removeEditThinking();
        addEditMessage('system', 'Error: ' + e);
        setStatus('Error');
    }
    
    isProcessing = false;
}

async function processEditResponse(response) {
    const lines = response.split('\n');
    let i = 0;
    let hasActions = false;
    let textBuffer = '';
    let readRequests = [];
    let inCodeBlock = false;
    
    while (i < lines.length) {
        const line = lines[i];
        const trimmed = line.trim();
        
        // Extract embedded directives: handle "some text READ:file" or "some text FILE:file"
        let directive = trimmed;
        if (!directive.startsWith('FILE:') && !directive.startsWith('CMD:') && !directive.startsWith('READ:')) {
            // Check if directive is embedded after other text
            const match = trimmed.match(/(?:^|\s)(FILE:|CMD:|READ:)(.*)/);
            if (match) {
                // There's text before the directive — flush it first
                const preText = trimmed.substring(0, trimmed.indexOf(match[1]));
                if (preText.trim()) textBuffer += preText + '\n';
                directive = match[1] + match[2];
            }
        }
        
        if (directive.startsWith('FILE:')) {
            // Flush text buffer
            if (textBuffer.trim()) {
                addEditMessage('assistant', textBuffer.trim());
                textBuffer = '';
            }
            
            const filePath = directive.substring(5).trim();
            let content = '';
            i++;
            while (i < lines.length && lines[i].trim() !== 'END_FILE') {
                // Skip markdown code block delimiters inside FILE blocks
                if (lines[i].trim().startsWith('```')) { i++; continue; }
                content += (content ? '\n' : '') + lines[i];
                i++;
            }
            i++; // skip END_FILE
            
            const fullPath = filePath.startsWith('/') ? filePath : `${project.path}/${filePath}`;
            try {
                await invoke('agent_create_file', { path: fullPath, content: content });
                addEditMessage('file-action', `Wrote: ${filePath} (${content.split('\n').length} lines)`);
                hasActions = true;
            } catch (e) {
                addEditMessage('system', `Failed to write ${filePath}: ${e}`);
            }
            continue;
            
        } else if (directive.startsWith('CMD:')) {
            if (textBuffer.trim()) {
                addEditMessage('assistant', textBuffer.trim());
                textBuffer = '';
            }
            
            const cmd = directive.substring(4).trim();
            if (cmd) {
                addEditMessage('cmd-action', `$ ${cmd}`);
                try {
                    const result = await invoke('agent_run_command', { command: cmd, cwd: project.path });
                    if (result.stdout) addEditMessage('cmd-action', result.stdout.substring(0, 1000));
                    if (result.stderr && !result.success) addEditMessage('system', result.stderr.substring(0, 500));
                    hasActions = true;
                } catch (e) {
                    addEditMessage('system', `Command failed: ${e}`);
                }
            }
            i++;
            continue;
            
        } else if (directive.startsWith('READ:')) {
            if (textBuffer.trim()) {
                addEditMessage('assistant', textBuffer.trim());
                textBuffer = '';
            }
            
            const filePath = directive.substring(5).trim();
            const fullPath = filePath.startsWith('/') ? filePath : `${project.path}/${filePath}`;
            try {
                const content = await invoke('agent_read_file', { path: fullPath });
                readRequests.push({ file: filePath, content: content });
                addEditMessage('file-action', `Read: ${filePath} (${content.split('\n').length} lines)`);
            } catch (e) {
                addEditMessage('system', `Could not read ${filePath}: ${e}`);
            }
            i++;
            continue;
            
        } else if (trimmed.startsWith('```')) {
            // Skip markdown delimiters
            i++;
        } else {
            textBuffer += line + '\n';
            i++;
        }
    }
    
    // Flush remaining text
    if (textBuffer.trim()) {
        addEditMessage('assistant', textBuffer.trim());
    }
    
    // If there were READ requests, send file contents back to agent for follow-up
    if (readRequests.length > 0 && editReadDepth < MAX_READ_DEPTH) {
        editReadDepth++;
        addEditMessage('thinking', 'Reading files and continuing...');
        
        let readContext = 'Here are the file contents you requested:\n\n';
        for (const req of readRequests) {
            const truncated = req.content.length > 3000 ? req.content.substring(0, 3000) + '\n...(truncated)' : req.content;
            readContext += `--- ${req.file} ---\n${truncated}\n\n`;
        }
        readContext += `\nOriginal request: "${lastEditRequest}"\nNow apply the fix. Output the COMPLETE fixed file contents using FILE:path/END_FILE format. Do NOT request more reads — apply changes now.`;
        
        try {
            const followUp = await invoke('agent_chat', {
                apiUrl: config.apiUrl,
                apiKey: config.apiKey,
                model: config.model,
                provider: config.provider,
                message: readContext,
                systemPrompt: SYSTEM_PROMPTS.edit,
            });
            
            removeEditThinking();
            await processEditResponse(followUp);
        } catch (e) {
            removeEditThinking();
            addEditMessage('system', 'Error during follow-up: ' + e);
        }
    } else if (readRequests.length > 0) {
        addEditMessage('system', 'Max file read depth reached. Please describe what else you need.');
    }
    
    // Refresh file tree if any files were modified
    if (hasActions) {
        await refreshFileTree();
    }
}

function addEditMessage(role, content) {
    const container = document.getElementById('editMessages');
    const div = document.createElement('div');
    div.className = `message ${role}`;
    div.textContent = content;
    container.appendChild(div);
    container.scrollTop = container.scrollHeight;
}

function removeEditThinking() {
    const thinking = document.querySelector('#editMessages .message.thinking');
    if (thinking) thinking.remove();
}

function escapeHtml(str) {
    return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

// ─── Settings ────────────────────────────────────────────────────────
function initSettings() {
    document.getElementById('settingsBtn').addEventListener('click', () => {
        // Load current config into settings
        document.getElementById('settingsApiUrl').value = config.apiUrl;
        document.getElementById('settingsApiKey').value = config.apiKey;
        document.getElementById('settingsModel').value = config.model;
        document.getElementById('settingsTheme').value = localStorage.getItem('theme') || 'dark';
        
        previousPhase = currentPhase;
        switchPhase('settings');
    });
    
    document.getElementById('saveSettingsBtn').addEventListener('click', () => {
        config.apiUrl = document.getElementById('settingsApiUrl').value.trim();
        config.apiKey = document.getElementById('settingsApiKey').value.trim();
        config.model = document.getElementById('settingsModel').value.trim();
        saveConfig();
        
        const theme = document.getElementById('settingsTheme').value;
        localStorage.setItem('theme', theme);
        applyTheme(theme);
        
        setStatus('Settings saved!');
        setTimeout(() => setStatus('Ready'), 1500);
        
        // Go back
        if (previousPhase && previousPhase !== 'settings') {
            switchPhase(previousPhase);
        }
    });
    
    document.getElementById('backFromSettings').addEventListener('click', () => {
        if (previousPhase && previousPhase !== 'settings') {
            switchPhase(previousPhase);
        } else {
            switchPhase('setup');
        }
    });
}

// ─── Theme ───────────────────────────────────────────────────────────
function initTheme() {
    const saved = localStorage.getItem('theme') || 'dark';
    applyTheme(saved);
    
    document.getElementById('themeBtn').addEventListener('click', () => {
        const current = document.body.getAttribute('data-theme');
        const next = current === 'light' ? 'dark' : 'light';
        applyTheme(next);
        localStorage.setItem('theme', next);
    });
}

function applyTheme(theme) {
    if (theme === 'light') {
        document.body.setAttribute('data-theme', 'light');
        document.getElementById('themeBtn').textContent = '\u2600\uFE0F';
    } else {
        document.body.removeAttribute('data-theme');
        document.getElementById('themeBtn').textContent = '\uD83C\uDF19';
    }
}

// ─── Header ──────────────────────────────────────────────────────────
function initHeader() {
    document.getElementById('newProjectBtn').addEventListener('click', async () => {
        await invoke('agent_reset');
        document.getElementById('qaMessages').innerHTML = '';
        document.getElementById('buildLog').innerHTML = '';
        document.getElementById('terminalOutput').innerHTML = '';
        document.getElementById('planReview').textContent = '';
        document.getElementById('fileTree').innerHTML = '';
        updateProgress(0);
        switchPhase('describe');
    });
}

// ─── Auto-detect run command ─────────────────────────────────────────
function detectRunCommand(files) {
    const has = (name) => files.some(f => f === name || f.endsWith('/' + name));
    const hasExt = (ext) => files.some(f => f.endsWith(ext));
    
    // Python - check common entry points in priority order
    if (has('run.py')) return 'python3 run.py';
    if (has('main.py')) return 'python3 main.py';
    if (has('app.py')) return 'python3 app.py';
    if (has('manage.py')) return 'python3 manage.py runserver';
    if (has('wsgi.py')) return 'python3 wsgi.py';
    // Find any top-level .py file as fallback
    if (has('requirements.txt') || has('setup.py') || has('pyproject.toml')) {
        const pyFile = files.find(f => f.endsWith('.py') && !f.includes('/'));
        if (pyFile) return `python3 ${pyFile}`;
    }
    
    // Node.js
    if (has('package.json')) {
        if (has('server.js')) return 'node server.js';
        if (has('index.js')) return 'node index.js';
        if (has('app.js')) return 'node app.js';
        return 'npm start';
    }
    
    // Go
    if (has('main.go')) return 'go run main.go';
    if (has('go.mod')) return 'go run .';
    
    // Rust
    if (has('Cargo.toml')) return 'cargo run';
    
    // Java
    if (has('pom.xml')) return 'mvn spring-boot:run';
    if (has('build.gradle')) return 'gradle run';
    
    // Ruby
    if (has('Gemfile') && has('config.ru')) return 'bundle exec ruby config.ru';
    
    // Generic Python fallback
    if (hasExt('.py')) {
        const pyFile = files.find(f => f.endsWith('.py') && !f.includes('/'));
        if (pyFile) return `python3 ${pyFile}`;
    }
    
    return null;
}

// ─── Bottom Panel (Console + Terminal) ───────────────────────────────
function initBottomPanel() {
    // Toggle button
    document.getElementById('toggleBottomPanelBtn').addEventListener('click', () => {
        const panel = document.getElementById('bottomPanel');
        panel.style.display = panel.style.display === 'none' ? 'flex' : 'none';
    });
    
    // --- Resize: Bottom Panel (vertical) ---
    const bpHandle = document.getElementById('bottomPanelResizeHandle');
    const bpPanel = document.getElementById('bottomPanel');
    let bpDragging = false;
    
    bpHandle.addEventListener('mousedown', (e) => {
        bpDragging = true;
        bpHandle.classList.add('active');
        document.body.style.cursor = 'row-resize';
        document.body.style.userSelect = 'none';
        e.preventDefault();
    });
    
    // --- Resize: Sidebar (horizontal) ---
    const sbHandle = document.getElementById('sidebarResizeHandle');
    const sidebar = document.getElementById('sidebar');
    let sbDragging = false;
    
    sbHandle.addEventListener('mousedown', (e) => {
        sbDragging = true;
        sbHandle.classList.add('active');
        document.body.style.cursor = 'col-resize';
        document.body.style.userSelect = 'none';
        e.preventDefault();
    });
    
    document.addEventListener('mousemove', (e) => {
        if (bpDragging) {
            const appRect = document.querySelector('.app').getBoundingClientRect();
            const newHeight = appRect.bottom - e.clientY - 28; // 28 = status bar
            bpPanel.style.height = Math.max(80, Math.min(newHeight, window.innerHeight * 0.6)) + 'px';
        }
        if (sbDragging) {
            const newWidth = e.clientX;
            sidebar.style.width = Math.max(140, Math.min(newWidth, 400)) + 'px';
        }
    });
    
    document.addEventListener('mouseup', () => {
        if (bpDragging) {
            bpDragging = false;
            bpHandle.classList.remove('active');
            document.body.style.cursor = '';
            document.body.style.userSelect = '';
        }
        if (sbDragging) {
            sbDragging = false;
            sbHandle.classList.remove('active');
            document.body.style.cursor = '';
            document.body.style.userSelect = '';
        }
    });
    
    // Close button
    document.getElementById('closeBottomPanel').addEventListener('click', () => {
        document.getElementById('bottomPanel').style.display = 'none';
    });
    
    // Clear button
    document.getElementById('clearBottomPanel').addEventListener('click', () => {
        const activeTab = document.querySelector('.bp-tab.active').dataset.tab;
        if (activeTab === 'console') {
            document.getElementById('consoleOutput').innerHTML = '';
        } else {
            document.getElementById('terminalInteractiveOutput').innerHTML = '';
        }
    });
    
    // Tab switching
    document.querySelectorAll('.bp-tab').forEach(tab => {
        tab.addEventListener('click', () => {
            document.querySelectorAll('.bp-tab').forEach(t => t.classList.remove('active'));
            document.querySelectorAll('.bp-content').forEach(c => c.classList.remove('active'));
            tab.classList.add('active');
            document.getElementById(tab.dataset.tab + 'Tab').classList.add('active');
        });
    });
    
    // Interactive terminal input
    const cmdInput = document.getElementById('terminalCmdInput');
    const cmdHistory = [];
    let cmdHistoryIdx = -1;
    
    cmdInput.addEventListener('keydown', async (e) => {
        if (e.key === 'Enter') {
            const cmd = cmdInput.value.trim();
            if (!cmd) return;
            
            cmdHistory.unshift(cmd);
            cmdHistoryIdx = -1;
            cmdInput.value = '';
            
            addTerminalInteractiveLine('info', `$ ${cmd}`);
            
            try {
                const cwd = project.path || '.';
                const result = await invoke('agent_run_command', { command: cmd, cwd: cwd });
                if (result.stdout) {
                    result.stdout.split('\n').forEach(l => addTerminalInteractiveLine('', l));
                }
                if (result.stderr) {
                    result.stderr.split('\n').forEach(l => addTerminalInteractiveLine(result.success ? 'warn' : 'error', l));
                }
            } catch (e) {
                addTerminalInteractiveLine('error', 'Error: ' + e);
            }
            
            logToConsole('info', `Terminal: ${cmd}`);
        } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            if (cmdHistoryIdx < cmdHistory.length - 1) {
                cmdHistoryIdx++;
                cmdInput.value = cmdHistory[cmdHistoryIdx];
            }
        } else if (e.key === 'ArrowDown') {
            e.preventDefault();
            if (cmdHistoryIdx > 0) {
                cmdHistoryIdx--;
                cmdInput.value = cmdHistory[cmdHistoryIdx];
            } else {
                cmdHistoryIdx = -1;
                cmdInput.value = '';
            }
        }
    });
}

function addTerminalInteractiveLine(type, text) {
    const output = document.getElementById('terminalInteractiveOutput');
    const line = document.createElement('div');
    line.className = `console-line ${type}`;
    line.textContent = text;
    output.appendChild(line);
    output.scrollTop = output.scrollHeight;
}

function logToConsole(type, message) {
    const output = document.getElementById('consoleOutput');
    if (!output) return;
    
    const line = document.createElement('div');
    line.className = `console-line ${type}`;
    
    const time = new Date().toLocaleTimeString('en-US', { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' });
    line.innerHTML = `<span class="cl-time">${time}</span>${escapeHtml(message)}`;
    
    output.appendChild(line);
    output.scrollTop = output.scrollHeight;
    
    // Auto-show panel on errors
    if (type === 'error') {
        document.getElementById('bottomPanel').style.display = 'flex';
    }
}

// ─── File Editor ─────────────────────────────────────────────────────
let currentEditingFile = '';

function initFileEditor() {
    // File tree click delegation
    document.getElementById('fileTree').addEventListener('click', (e) => {
        const item = e.target.closest('.file-tree-item');
        if (!item) return;
        
        const filePath = item.dataset.file;
        if (filePath) openFileEditor(filePath);
    });
    
    // Save button
    document.getElementById('fileEditorSaveBtn').addEventListener('click', async () => {
        const content = document.getElementById('fileEditorContent').value;
        const fullPath = `${project.path}/${currentEditingFile}`;
        
        try {
            await invoke('agent_create_file', { path: fullPath, content: content });
            logToConsole('success', `Saved: ${currentEditingFile}`);
            setStatus(`Saved ${currentEditingFile}`);
        } catch (e) {
            logToConsole('error', `Failed to save ${currentEditingFile}: ${e}`);
            alert('Save failed: ' + e);
        }
    });
    
    // Close button
    document.getElementById('fileEditorCloseBtn').addEventListener('click', () => {
        document.getElementById('fileEditorModal').style.display = 'none';
        currentEditingFile = '';
    });
    
    // Tab key support in textarea
    document.getElementById('fileEditorContent').addEventListener('keydown', (e) => {
        if (e.key === 'Tab') {
            e.preventDefault();
            const ta = e.target;
            const start = ta.selectionStart;
            const end = ta.selectionEnd;
            ta.value = ta.value.substring(0, start) + '    ' + ta.value.substring(end);
            ta.selectionStart = ta.selectionEnd = start + 4;
        }
        // Ctrl+S / Cmd+S to save
        if ((e.ctrlKey || e.metaKey) && e.key === 's') {
            e.preventDefault();
            document.getElementById('fileEditorSaveBtn').click();
        }
    });
    
    // Close on Escape
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && document.getElementById('fileEditorModal').style.display !== 'none') {
            document.getElementById('fileEditorModal').style.display = 'none';
            currentEditingFile = '';
        }
    });
}

async function openFileEditor(relativePath) {
    const fullPath = `${project.path}/${relativePath}`;
    
    // Check if it's a binary/image file
    const binaryExts = ['.png', '.jpg', '.jpeg', '.gif', '.bmp', '.ico', '.svg', '.woff', '.woff2', '.ttf', '.eot', '.mp3', '.mp4', '.zip', '.tar', '.gz', '.pdf'];
    if (binaryExts.some(ext => relativePath.toLowerCase().endsWith(ext))) {
        logToConsole('warn', `Cannot edit binary file: ${relativePath}`);
        return;
    }
    
    try {
        const content = await invoke('agent_read_file', { path: fullPath });
        currentEditingFile = relativePath;
        
        document.getElementById('fileEditorPath').textContent = relativePath;
        document.getElementById('fileEditorContent').value = content;
        document.getElementById('fileEditorModal').style.display = 'flex';
        
        logToConsole('info', `Opened: ${relativePath}`);
    } catch (e) {
        logToConsole('error', `Cannot open ${relativePath}: ${e}`);
    }
}

// ─── Utilities ───────────────────────────────────────────────────────
function setStatus(text) {
    document.getElementById('statusText').textContent = text;
    logToConsole('info', text);
}
