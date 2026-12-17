import { createHttpPhotosService } from './httpPhotosService';
import { createMockPhotosService } from './mockPhotosService';
import type { PhotosCapabilities, PhotosService } from './types';

export * from './types';
export { normalizeAndValidateBib } from './mockPhotosService';

export function createPhotosService(capabilities: PhotosCapabilities): PhotosService {
  if (capabilities.isSimulation || capabilities.faceSearch.mode === 'mock' || capabilities.bibSearch.mode === 'mock') {
    return createMockPhotosService(capabilities);
  }
  return createHttpPhotosService();
}
