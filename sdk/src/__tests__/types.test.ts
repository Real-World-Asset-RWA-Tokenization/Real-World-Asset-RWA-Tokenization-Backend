import { KycStatusLabel, KycStatus } from '../types';
import * as entry from '../index';

describe('KycStatusLabel', () => {
  it('maps all four KYC statuses', () => {
    expect(KycStatusLabel[0]).toBe('Unknown');
    expect(KycStatusLabel[1]).toBe('Pending');
    expect(KycStatusLabel[2]).toBe('Approved');
    expect(KycStatusLabel[3]).toBe('Rejected');
  });

  it('covers the full KycStatus union', () => {
    const statuses: KycStatus[] = [0, 1, 2, 3];
    for (const s of statuses) {
      expect(KycStatusLabel[s]).toBeDefined();
    }
  });
});

describe('SDK client surface', () => {
  it('exposes all five clients from the package entrypoint', () => {
    // Static smoke check: the entrypoint re-exports these names.
    const exports = entry as Record<string, unknown>;
    for (const name of [
      'RwaTokenizationSDK',
      'RwaTokenClient',
      'ComplianceClient',
      'InvestorRegistryClient',
      'DividendClient',
      'IdentityVerifierClient',
    ]) {
      expect(exports[name]).toBeDefined();
    }
  });
});
