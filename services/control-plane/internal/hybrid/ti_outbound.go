package hybrid

import (
	"crypto/sha256"
	"encoding/hex"
	"strings"
)

// TIOutboundStatusStub — helper is not Portal TI marketplace (Hybrid 3–4). CD-C-05.
const TIOutboundStatusStub = "stub"

// PseudonymizeTIOutbound — L-02: псевдонимизация исходящего TI payload (без PII).
func PseudonymizeTIOutbound(raw string, salt string) string {
	if salt == "" {
		salt = "era-ti-salt"
	}
	h := sha256.Sum256([]byte(salt + "|" + strings.TrimSpace(raw)))
	return "ti-" + hex.EncodeToString(h[:8])
}

// TIOutboundAuditEntry — метаданные egress без сырого IOC.
type TIOutboundAuditEntry struct {
	Kind        string `json:"kind"`
	Status      string `json:"status"` // always "stub" until Hybrid-Roadmap-3-4 marketplace
	PseudonymID string `json:"pseudonym_id"`
	Bytes       int    `json:"bytes"`
}

func BuildTIOutboundAudit(kind, raw string, salt string) TIOutboundAuditEntry {
	return TIOutboundAuditEntry{
		Kind:        kind,
		Status:      TIOutboundStatusStub,
		PseudonymID: PseudonymizeTIOutbound(raw, salt),
		Bytes:       len(raw),
	}
}
