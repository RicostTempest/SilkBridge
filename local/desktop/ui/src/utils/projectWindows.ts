import { WebviewWindow } from '@tauri-apps/api/webviewWindow';

function projectWindowLabel(projectId: number) {
  return `project-${projectId}`;
}

/** Open one native workbench window per project and focus an existing one. */
export async function openProjectWindow(projectId: number, title?: string): Promise<boolean> {
  if (!Number.isSafeInteger(projectId) || projectId <= 0) {
    return false;
  }
  try {
    const label = projectWindowLabel(projectId);
    const existing = await WebviewWindow.getByLabel(label);
    if (existing) {
      await existing.show();
      await existing.setFocus();
      return true;
    }

    const window = new WebviewWindow(label, {
      url: `/projects/${projectId}`,
      title: title || `API 工作台 · 项目 ${projectId}`,
      width: 1280,
      height: 820,
      minWidth: 980,
      minHeight: 640,
      decorations: false,
      shadow: true,
      resizable: true
    });
    return await new Promise<boolean>((resolve) => {
      let settled = false;
      const finish = (value: boolean) => {
        if (!settled) {
          settled = true;
          resolve(value);
        }
      };
      void window.once('tauri://created', async () => {
        try {
          await window.show();
          await window.setFocus();
        } finally {
          finish(true);
        }
      });
      void window.once('tauri://error', () => finish(false));
      window.setFocus().catch(() => undefined);
      window.show().catch(() => undefined);
    });
  } catch (error) {
    console.error('Unable to open project window', error);
    return false;
  }
}

/** Open the business orchestration workspace in its own native window. */
export async function openFlowsWindow(projectId: number, title?: string): Promise<boolean> {
  if (!Number.isSafeInteger(projectId) || projectId <= 0) return false;
  try {
    const label = `flows-${projectId}`;
    const existing = await WebviewWindow.getByLabel(label);
    if (existing) {
      await existing.show();
      await existing.setFocus();
      return true;
    }

    const window = new WebviewWindow(label, {
      url: `/projects/${projectId}/flows`,
      title: title || `业务编排 · 项目 ${projectId}`,
      width: 1480,
      height: 920,
      minWidth: 1100,
      minHeight: 700,
      maximized: true,
      decorations: false,
      shadow: true,
      resizable: true
    });
    return await new Promise<boolean>((resolve) => {
      let settled = false;
      const finish = (value: boolean) => { if (!settled) { settled = true; resolve(value); } };
      void window.once('tauri://created', async () => {
        try {
          await window.show();
          await window.setFocus();
          finish(true);
        } catch (error) {
          console.error('Unable to show flows window', error);
          finish(false);
        }
      });
      void window.once('tauri://error', (event) => {
        console.error('Unable to create flows window', event);
        finish(false);
      });
      window.setFocus().catch(() => undefined);
      window.show().catch(() => undefined);
    });
  } catch (error) {
    console.error('Unable to open flows window', error);
    return false;
  }
}

/** Open one API operation in a detached native window without replacing the project window. */
export async function openOperationWindow(projectId: number, aggregateKey: string, layout: 'right' | 'bottom' = 'right'): Promise<boolean> {
  if (!Number.isSafeInteger(projectId) || projectId <= 0 || !aggregateKey) return false;
  try {
    const label = `operation-${projectId}-${crypto.randomUUID()}`;
    const window = new WebviewWindow(label, {
      url: `/projects/${projectId}?detachedOperation=${encodeURIComponent(aggregateKey)}&layout=${layout}&view=docs`,
      title: 'API 文档 · 接口',
      width: layout === 'right' ? 980 : 1280,
      height: layout === 'right' ? 820 : 620,
      minWidth: 760,
      minHeight: 520,
      decorations: false,
      shadow: true,
      resizable: true
    });
    return await new Promise<boolean>((resolve) => {
      let settled = false;
      const finish = (value: boolean) => { if (!settled) { settled = true; resolve(value); } };
      void window.once('tauri://created', async () => {
        try {
          await window.show();
          await window.setFocus();
          finish(true);
        } catch (error) {
          console.error('Unable to show detached operation window', error);
          finish(false);
        }
      });
      void window.once('tauri://error', (event) => {
        console.error('Unable to create detached operation window', event);
        finish(false);
      });
    });
  } catch (error) {
    console.error('Unable to open detached operation window', error);
    return false;
  }
}
