export class SdfTrap extends Error {}
export type SdfPresence<T> = {readonly kind:"none"} | {readonly kind:"some"; readonly value:T};
export type SdfResult<T,E> = {readonly kind:"ok"; readonly value:T} | {readonly kind:"err"; readonly error:E};
export interface SdfOutput<T> { value: T }
export function sdfOutput<T>(): SdfOutput<T> {
  let initialized = false;
  let stored: T;
  return {
    get value() { if (!initialized) throw new SdfTrap(); return stored; },
    set value(value) { stored = value; initialized = true; },
  };
}
export class SdfByteStorageOwner {
  #bytes: Uint8Array | undefined;
  private constructor(source: Uint8Array) { this.#bytes = new Uint8Array(source); }
  static copyFrom(source: Uint8Array): SdfByteStorageOwner {
    if (!(source instanceof Uint8Array)) throw new SdfTrap();
    return new SdfByteStorageOwner(source);
  }
  static take(owner: SdfByteStorageOwner): Uint8Array {
    if (typeof owner !== "object" || owner === null || !(#bytes in owner)) throw new SdfTrap();
    const bytes = owner.#bytes;
    if (bytes === undefined) throw new SdfTrap();
    owner.#bytes = undefined;
    return bytes;
  }
}
export class SdfRaisedError extends Error {
    private readonly classifications: ReadonlyArray<readonly [string, number]>;
    private readonly cleanup: SdfRaisedError[] = [];
    private readonly observations: Array<{layout: string; owner: symbol | undefined; value: unknown} | undefined> = [];
    constructor(message: string, readonly payload: unknown, classifications: ReadonlyArray<readonly [string, number]>,
        readonly inner?: SdfRaisedError) {
        super(message);
        this.classifications = classifications.map(([name, version]) => [name, version] as const);
    }
    get classification(): readonly [string, number] | undefined {
        const key = this.classifications[0];
        return key === undefined ? undefined : [key[0], key[1]];
    }
    matches(name: string, version: number): boolean {
        return this.classifications.some(key => key[0] === name && key[1] === version);
    }
    get cleanupCount(): bigint { return BigInt(this.cleanup.length); }
    get cleanupFailures(): readonly SdfRaisedError[] { return this.cleanup.slice(); }
    addCleanupFailure(failure: SdfRaisedError): void { this.cleanup.push(failure); }
    setObservation(role: number, layout: string, owner: symbol | undefined, value: unknown): void {
        this.observations[role] = {layout, owner, value};
    }
    inspect(role: number, layout: string, owner: symbol | undefined): {value: unknown} | undefined {
        const observation = this.observations[role];
        return observation !== undefined && observation.layout === layout && observation.owner === owner
            ? {value: observation.value} : undefined;
    }
}
