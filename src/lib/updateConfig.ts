const RELEASE_REPO = "";

function normalizeVersion(version?: string | null): string | null {
  if (!version) {
    return null;
  }

  return version.startsWith("v") ? version : `v${version}`;
}

export function isAppUpdateEnabled(): boolean {
  return RELEASE_REPO.trim().length > 0;
}

export function getReleaseNotesUrl(version?: string | null): string | null {
  if (!isAppUpdateEnabled()) {
    return null;
  }

  const normalized = normalizeVersion(version);
  if (!normalized) {
    return `https://github.com/${RELEASE_REPO}/releases`;
  }

  return `https://github.com/${RELEASE_REPO}/releases/tag/${normalized}`;
}
