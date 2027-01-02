import { useState } from 'react';
import {
  AlertTriangle,
  KeyRound,
  Lock,
  ShieldCheck,
  Trash2,
  Unlock,
} from 'lucide-react';
import type { VaultUnlockMode } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { StatusPill } from '../shared/StatusPill';
import { DecisionModelSection } from './DecisionModelSection';
import { ClassifierModelSection } from './ClassifierModelSection';
import { ModelCatalogSection } from './ModelCatalogSection';

export function OpenRouterTab() {
  const {
    apiKeyStatus,
    models,
    error,
    saveApiKey,
    saveApiKeyVault,
    unlockVault,
    lockVault,
    removeApiKey,
    syncModels,
  } = useSettingsStore();

  const [keyInput, setKeyInput] = useState('');
  const [vaultMode, setVaultMode] = useState<VaultUnlockMode>('passphrase');
  const [passphrase, setPassphrase] = useState('');
  const [confirmPassphrase, setConfirmPassphrase] = useState('');
  const [unlockInput, setUnlockInput] = useState('');
  const [localError, setLocalError] = useState<string | null>(null);
  const [rotating, setRotating] = useState(false);
  const [saving, setSaving] = useState(false);
  const [unlocking, setUnlocking] = useState(false);

  const useVaultSetup = apiKeyStatus != null && !apiKeyStatus.os_keyring_available;
  const isVaultLocked = Boolean(apiKeyStatus?.configured && apiKeyStatus.locked);

  const clearSecretInputs = () => {
    setKeyInput('');
    setPassphrase('');
    setConfirmPassphrase('');
    setUnlockInput('');
  };

  const handleSaveKey = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!keyInput.trim() || saving) return;
    setLocalError(null);

    if (useVaultSetup && vaultMode === 'passphrase') {
      if (passphrase.length < 8) {
        setLocalError('Vault passphrase must be at least 8 characters.');
        return;
      }
      if (passphrase !== confirmPassphrase) {
        setLocalError('Vault passphrases do not match.');
        return;
      }
    }

    setSaving(true);
    try {
      const ok = useVaultSetup
        ? await saveApiKeyVault(
            keyInput,
            vaultMode,
            vaultMode === 'passphrase' ? passphrase : null,
          )
        : await saveApiKey(keyInput);
      if (ok) {
        setRotating(false);
        if (models.length === 0) {
          void syncModels(true);
        }
      }
    } finally {
      // Clear raw key and passphrase from React state immediately (OWASP one-way IPC hygiene)
      clearSecretInputs();
      setSaving(false);
    }
  };

  const handleUnlock = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!unlockInput || unlocking) return;
    setLocalError(null);
    setUnlocking(true);
    try {
      const ok = await unlockVault(unlockInput);
      if (ok && models.length === 0) {
        void syncModels(true);
      }
    } finally {
      setUnlockInput('');
      setUnlocking(false);
    }
  };

  const showKeyForm = !apiKeyStatus?.configured || rotating;
  const bannerError = localError ?? error;

  const renderBackendPill = () => {
    switch (apiKeyStatus?.backend) {
      case 'os_keyring':
        return (
          <StatusPill tone="emerald">
            <Lock className="h-3 w-3" />
            OS Keyring · Backend Only
          </StatusPill>
        );
      case 'encrypted_vault_passphrase':
        return apiKeyStatus.locked ? (
          <StatusPill tone="amber">
            <Lock className="h-3 w-3" />
            Encrypted Vault · Locked
          </StatusPill>
        ) : (
          <StatusPill tone="emerald">
            <ShieldCheck className="h-3 w-3" />
            Encrypted Vault (Argon2id + AES-256-GCM)
          </StatusPill>
        );
      case 'encrypted_vault_auto':
        return apiKeyStatus.locked ? (
          <StatusPill tone="red">
            <AlertTriangle className="h-3 w-3" />
            Encrypted Vault · Keyfile Error
          </StatusPill>
        ) : (
          <StatusPill tone="cyan">
            <ShieldCheck className="h-3 w-3" />
            Encrypted Vault (Auto-Unlock)
          </StatusPill>
        );
      case 'unavailable':
        return (
          <StatusPill tone="amber">
            <ShieldCheck className="h-3 w-3" />
            No OS Keyring · Encrypted Vault Ready
          </StatusPill>
        );
      default:
        return (
          <StatusPill tone="slate">
            <Lock className="h-3 w-3" />
            Backend Credential Store
          </StatusPill>
        );
    }
  };

  return (
    <div className="space-y-6">
      {bannerError && (
        <div className="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300">
          {bannerError}
        </div>
      )}

      {/* OWASP API Key & Encrypted Fallback Vault Section */}
      <section className="space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="text-sm font-semibold text-slate-100">
            {useVaultSetup
              ? 'OpenRouter API Key (Encrypted Local Vault)'
              : 'OpenRouter API Key (OWASP OS Keyring)'}
          </h3>
          {renderBackendPill()}
        </div>

        {apiKeyStatus?.diagnostic && (
          <div className="rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-200">
            {apiKeyStatus.diagnostic}
          </div>
        )}

        {showKeyForm ? (
          <form onSubmit={(e) => void handleSaveKey(e)} className="space-y-3">
            {useVaultSetup && (
              <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                <button
                  type="button"
                  onClick={() => {
                    setVaultMode('passphrase');
                    setLocalError(null);
                  }}
                  className={`rounded-lg border p-2.5 text-left transition ${
                    vaultMode === 'passphrase'
                      ? 'border-sky-400/60 bg-sky-500/10'
                      : 'border-[#262c36] bg-[#0d1117] hover:border-slate-600'
                  }`}
                >
                  <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
                    <Lock className="h-3.5 w-3.5 text-sky-400" />
                    Passphrase-Locked
                    <span className="ml-auto rounded bg-sky-500/20 px-1.5 py-0.5 text-[10px] text-sky-300">
                      Recommended
                    </span>
                  </div>
                  <p className="mt-1 text-[11px] leading-snug text-slate-400">
                    Argon2id + AES-256-GCM. Enter passphrase once per launch; true at-rest
                    encryption.
                  </p>
                </button>

                <button
                  type="button"
                  onClick={() => {
                    setVaultMode('auto_local');
                    setPassphrase('');
                    setConfirmPassphrase('');
                    setLocalError(null);
                  }}
                  className={`rounded-lg border p-2.5 text-left transition ${
                    vaultMode === 'auto_local'
                      ? 'border-cyan-400/60 bg-cyan-500/10'
                      : 'border-[#262c36] bg-[#0d1117] hover:border-slate-600'
                  }`}
                >
                  <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
                    <KeyRound className="h-3.5 w-3.5 text-cyan-400" />
                    Auto-Unlocked
                    <span className="ml-auto rounded bg-cyan-500/20 px-1.5 py-0.5 text-[10px] text-cyan-300">
                      Webtop / proot
                    </span>
                  </div>
                  <p className="mt-1 text-[11px] leading-snug text-slate-400">
                    AES-256-GCM + 0600 local keyfile. No startup prompt; avoids plaintext on disk.
                  </p>
                </button>
              </div>
            )}

            <div className="flex gap-2">
              <input
                type="password"
                value={keyInput}
                onChange={(e) => setKeyInput(e.target.value)}
                placeholder="sk-or-v1-..."
                autoComplete="off"
                autoCorrect="off"
                spellCheck={false}
                className="flex-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 font-mono text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
              />
              {!useVaultSetup || vaultMode === 'auto_local' ? (
                <button
                  type="submit"
                  disabled={saving || !keyInput.trim()}
                  className="rounded-lg bg-sky-500 px-3.5 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-40"
                >
                  {saving ? 'Encrypting...' : useVaultSetup ? 'Encrypt & Save' : 'Save Key'}
                </button>
              ) : null}
              {rotating && (!useVaultSetup || vaultMode === 'auto_local') && (
                <button
                  type="button"
                  onClick={() => {
                    clearSecretInputs();
                    setLocalError(null);
                    setRotating(false);
                  }}
                  className="rounded-lg border border-[#262c36] px-3 py-2 text-xs text-slate-400 hover:text-slate-200"
                >
                  Cancel
                </button>
              )}
            </div>

            {useVaultSetup && vaultMode === 'passphrase' && (
              <div className="space-y-2">
                <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                  <input
                    type="password"
                    value={passphrase}
                    onChange={(e) => setPassphrase(e.target.value)}
                    placeholder="Vault passphrase (min 8 chars)"
                    autoComplete="new-password"
                    spellCheck={false}
                    className="rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
                  />
                  <input
                    type="password"
                    value={confirmPassphrase}
                    onChange={(e) => setConfirmPassphrase(e.target.value)}
                    placeholder="Confirm vault passphrase"
                    autoComplete="new-password"
                    spellCheck={false}
                    className="rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
                  />
                </div>
                <div className="flex items-center justify-end gap-2">
                  {rotating && (
                    <button
                      type="button"
                      onClick={() => {
                        clearSecretInputs();
                        setLocalError(null);
                        setRotating(false);
                      }}
                      className="rounded-lg border border-[#262c36] px-3 py-2 text-xs text-slate-400 hover:text-slate-200"
                    >
                      Cancel
                    </button>
                  )}
                  <button
                    type="submit"
                    disabled={saving || !keyInput.trim() || !passphrase || !confirmPassphrase}
                    className="rounded-lg bg-sky-500 px-3.5 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-40"
                  >
                    {saving ? 'Encrypting Vault...' : 'Encrypt & Save Key'}
                  </button>
                </div>
              </div>
            )}

            {useVaultSetup && vaultMode === 'auto_local' && (
              <p className="text-[11px] leading-relaxed text-slate-400">
                Stored encrypted in <code className="font-mono text-slate-300">~/.crustagent/vault.enc</code>{' '}
                (0600) with a local keyfile (<code className="font-mono text-slate-300">.vault.key</code>).
                Anyone with full read access to your home directory can read both files.
              </p>
            )}
          </form>
        ) : isVaultLocked ? (
          <div className="space-y-3 rounded-lg border border-amber-500/30 bg-[#0d1117] p-3.5">
            {apiKeyStatus?.backend === 'encrypted_vault_passphrase' ? (
              <form onSubmit={(e) => void handleUnlock(e)} className="flex gap-2">
                <input
                  type="password"
                  value={unlockInput}
                  onChange={(e) => setUnlockInput(e.target.value)}
                  placeholder="Enter vault passphrase to unlock session..."
                  autoComplete="off"
                  spellCheck={false}
                  className="flex-1 rounded-lg border border-[#262c36] bg-[#131820] px-3 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
                />
                <button
                  type="submit"
                  disabled={unlocking || !unlockInput}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-amber-400 px-3.5 py-2 text-xs font-semibold text-slate-950 transition hover:bg-amber-300 disabled:opacity-40"
                >
                  <Unlock className="h-3.5 w-3.5" />
                  {unlocking ? 'Unlocking...' : 'Unlock'}
                </button>
              </form>
            ) : (
              <p className="text-xs text-amber-200">
                Local vault could not auto-unlock. Re-enter your API key or remove the vault below.
              </p>
            )}
            <div className="flex items-center justify-end gap-2">
              <button
                type="button"
                onClick={() => setRotating(true)}
                className="rounded-md border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs font-medium text-slate-200 hover:border-sky-400/50"
              >
                Replace Key / Mode
              </button>
              <button
                type="button"
                onClick={() => void removeApiKey()}
                className="inline-flex items-center gap-1 rounded-md border border-red-500/30 bg-red-500/10 px-2.5 py-1 text-xs font-medium text-red-300 hover:bg-red-500/20"
              >
                <Trash2 className="h-3 w-3" />
                Remove Vault
              </button>
            </div>
          </div>
        ) : (
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-[#262c36] bg-[#0d1117] px-3.5 py-2.5">
            <code className="font-mono text-xs text-slate-200">
              {apiKeyStatus?.masked_tail ?? 'sk-or-••••••••'}
            </code>
            <div className="flex items-center gap-2">
              {apiKeyStatus?.backend === 'encrypted_vault_passphrase' && (
                <button
                  type="button"
                  onClick={() => void lockVault()}
                  className="inline-flex items-center gap-1 rounded-md border border-amber-500/30 bg-amber-500/10 px-2.5 py-1 text-xs font-medium text-amber-200 hover:bg-amber-500/20"
                >
                  <Lock className="h-3 w-3" />
                  Lock
                </button>
              )}
              <button
                type="button"
                onClick={() => {
                  setVaultMode(
                    apiKeyStatus?.backend === 'encrypted_vault_auto' ? 'auto_local' : 'passphrase',
                  );
                  setRotating(true);
                }}
                className="rounded-md border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs font-medium text-slate-200 hover:border-sky-400/50"
              >
                {useVaultSetup ? 'Rotate / Switch Mode' : 'Rotate Key'}
              </button>
              <button
                type="button"
                onClick={() => void removeApiKey()}
                className="inline-flex items-center gap-1 rounded-md border border-red-500/30 bg-red-500/10 px-2.5 py-1 text-xs font-medium text-red-300 hover:bg-red-500/20"
              >
                <Trash2 className="h-3 w-3" />
                Remove
              </button>
            </div>
          </div>
        )}

        <p className="text-[11px] text-slate-400">
          App Attribution: <span className="font-mono text-slate-300">CrustAgent</span>{' '}
          (<span className="font-mono">X-OpenRouter-Title</span> +{' '}
          <span className="font-mono">HTTP-Referer: https://crustagent.app</span>)
        </p>
      </section>

      {/* Model Catalog */}
      <ModelCatalogSection />

      {/* Decision Models */}
      <DecisionModelSection />

      {/* Classifier Model */}
      <ClassifierModelSection />
    </div>
  );
}
