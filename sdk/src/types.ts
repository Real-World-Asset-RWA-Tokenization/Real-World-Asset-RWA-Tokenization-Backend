export interface TokenMetadata {
  name: string;
  symbol: string;
  decimals: number;
}

export interface AssetInfo {
  assetType?: string;
  jurisdiction?: string;
  assetClass?: string;
  metadataUri?: string;
}

export interface InvestorInfo {
  registeredAt: number;
  jurisdiction: string;
  accredited: boolean;
  kycStatus: number;
  kycProviderRef: string;
  metadataUri: string;
}

export interface DividendInfo {
  totalDeposited: string;
  totalDistributed: string;
  totalUndistributed: string;
  distPerShare: string;
  totalSnapshot: string;
  snapshotCount: number;
  snapshotLedger: number;
}

export interface ComplianceConfig {
  allowedJurisdictions: string[];
  defaultTransferLimit: string;
}

export type KycStatus = 0 | 1 | 2 | 3;

export const KycStatusLabel: Record<KycStatus, string> = {
  0: 'Unknown',
  1: 'Pending',
  2: 'Approved',
  3: 'Rejected',
};
