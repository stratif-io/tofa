export interface Account { issuer: string; name: string; secret: string; added: number }

/** The accounts of the demo vault. They open nothing, so their secrets can be read by everyone. */
export const ACCOUNTS: readonly Account[] = [
  { issuer: 'GitHub', name: 'sirwink', secret: 'JBSWY3DPEHPK3PXP', added: 1797971761 },
  { issuer: 'npm', name: 'sirwink', secret: 'ME2DSMRZGAYTKMRTGMZTKMBR', added: 1797971761 },
  { issuer: 'AWS', name: 'prod-admin', secret: 'KRSXG5DJNZSXEZJONFXG65DI', added: 1797971761 },
  { issuer: 'Cloudflare', name: 'ops@example.com', secret: 'MFRGGZDFM5UHIJBQGAYDQNZQ', added: 1797971761 },
  { issuer: 'Stripe', name: 'billing@example.com', secret: 'NBQXG3DTMVZWS5CHN52GS5DI', added: 1797971761 },
  { issuer: 'GitLab', name: 'sirwink', secret: 'OBQXG43XN5ZGIZLTGQ3DSNJR', added: 1797971762 },
  { issuer: 'Docker', name: 'sirwink', secret: 'PFXXK4TTMVRXEZLUNBSXEZJB', added: 1797971762 },
  { issuer: 'Google', name: 'sirwink@example.com', secret: 'NNSWK4DJNZTXG5DFMFWGS3TH', added: 1797971762 },
];
