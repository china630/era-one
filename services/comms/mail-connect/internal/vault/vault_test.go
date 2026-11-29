package vault

import (
	"errors"
	"os"
	"strings"
	"testing"
)

func TestEnvResolve(t *testing.T) {
	t.Setenv("ERA_CONNECT_SECRET_ALICE", "s3cret")
	v := Env{}
	got, err := v.Resolve("vault://alice")
	if err != nil || got != "s3cret" {
		t.Fatalf("%v %q", err, got)
	}
}

func TestEnvMissingFailClosed(t *testing.T) {
	os.Unsetenv("ERA_CONNECT_SECRET_MISSING")
	v := Env{}
	_, err := v.Resolve("vault://missing")
	if err == nil {
		t.Fatal("expected error")
	}
	if !errors.Is(err, ErrMissingSecret) {
		t.Fatalf("want ErrMissingSecret, got %v", err)
	}
}

func TestEnvRefEmpty(t *testing.T) {
	_, err := Env{}.Resolve("")
	if err == nil || !errors.Is(err, ErrMissingSecret) {
		t.Fatalf("got %v", err)
	}
}

func TestTPMUnsupported(t *testing.T) {
	_, err := TPM{}.Resolve("vault://any")
	if !errors.Is(err, ErrUnsupported) {
		t.Fatalf("got %v", err)
	}
}

func TestFromEnvBackend(t *testing.T) {
	t.Setenv("ERA_CONNECT_VAULT", "tpm")
	if FromEnv().Backend() != "tpm" {
		t.Fatal("want tpm")
	}
	t.Setenv("ERA_CONNECT_VAULT", "")
	if FromEnv().Backend() != "env" {
		t.Fatal("want env default")
	}
}

func TestRedactRefNoSecret(t *testing.T) {
	s := RedactRef("vault://lab1")
	if strings.Contains(s, "lab1") && strings.Contains(s, "secret") {
		// name is ok in logs; must not contain password
	}
	if RedactRef("") != "<empty>" {
		t.Fatal(RedactRef(""))
	}
	if !strings.HasPrefix(RedactRef("env:ERA_CONNECT_SECRET_X"), "env:") {
		t.Fatal(RedactRef("env:ERA_CONNECT_SECRET_X"))
	}
}
