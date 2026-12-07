// The text and the Node error code of a caught value, so `catch (e)` needs no cast.
import { isObj } from '../shared/json.js';

export const errorText = (e: unknown): string => (e instanceof Error ? e.message : String(e));
/** The `code` of a Node system error (`ENOENT`, ...), else undefined. */
export const errorCode = (e: unknown): string | undefined => (isObj(e) && typeof e['code'] === 'string' ? e['code'] : undefined);
