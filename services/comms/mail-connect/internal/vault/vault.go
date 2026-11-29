// Package vault — credential resolver for Mail Connect (air-gap: no plaintext in API).
package vault

import (
	"errors"
	"fmt"
	"os"
	"strings"
)

// ErrMissingSecret — fail-closed when ref cannot resolve.
var ErrMissingSecret = errors.New("vault: secret not found")

// ErrUnsupported — backend not available in this build/environment (e.g. TPM field).
var ErrUnsupported = errors.New("vault: backend not supported")

// Vault resolves password_ref without logging secret values.
type Vault interface {
	Backend() string
	Resolve(ref string) (string, error)
}

// Env — lab backend: env:VAR, vault://name → ERA_CONNECT_SECRET_<NAME>.
type Env struct{}

func (Env) Backend() string { return "env" }

func (Env) Resolve(ref string) (string, error) {
	ref = strings.TrimSpace(ref)
	if ref == "" {
		return "", fmt.Errorf("%w: empty password_ref", ErrMissingSecret)
	}
	if strings.HasPrefix(ref, "env:") {
		name := ref[4:]
		v := os.Getenv(name)
		if v == "" {
			return "", fmt.Errorf("%w: env %s empty", ErrMissingSecret, name)
		}
		return v, nil
	}
	name := ref
	name = strings.TrimPrefix(name, "vault://")
	name = strings.TrimPrefix(name, "secret://")
	key := "ERA_CONNECT_SECRET_" + strings.ToUpper(strings.ReplaceAll(name, "-", "_"))
	if v := os.Getenv(key); v != "" {
		return v, nil
	}
	if v := os.Getenv("ERA_CONNECT_SECRET_" + name); v != "" {
		return v, nil
	}
	return "", fmt.Errorf("%w for ref %q (set %s)", ErrMissingSecret, ref, key)
}

// TPM — field hook; lab returns ErrUnsupported (GAP-P1-02 field ⏸).
type TPM struct{}

func (TPM) Backend() string { return "tpm" }

func (TPM) Resolve(_ string) (string, error) {
	return "", ErrUnsupported
}

// FromEnv selects backend: ERA_CONNECT_VAULT=env|tpm (default env).
func FromEnv() Vault {
	switch strings.ToLower(strings.TrimSpace(os.Getenv("ERA_CONNECT_VAULT"))) {
	case "tpm":
		return TPM{}
	default:
		return Env{}
	}
}

// RedactRef returns a log-safe representation of a password ref.
func RedactRef(ref string) string {
	ref = strings.TrimSpace(ref)
	if ref == "" {
		return "<empty>"
	}
	if strings.HasPrefix(ref, "env:") {
		return "env:" + ref[4:]
	}
	name := strings.TrimPrefix(strings.TrimPrefix(ref, "vault://"), "secret://")
	if name == "" {
		return "vault:<redacted>"
	}
	return "vault://" + name
}
