package kms

import (
	"errors"
	"testing"
)

func TestEnforceHSMRequiredDeniesSoftware(t *testing.T) {
	t.Setenv("ERA_HSM_REQUIRED", "1")
	if err := EnforceHSMRequired(NewSoftwareSealed()); !errors.Is(err, ErrHSMRequired) {
		t.Fatalf("want ErrHSMRequired, got %v", err)
	}
	t.Setenv("ERA_HSM_REQUIRED", "")
	if err := EnforceHSMRequired(NewSoftwareSealed()); err != nil {
		t.Fatal(err)
	}
}

func TestSelectProviderHSMRequired(t *testing.T) {
	t.Setenv("ERA_HSM_REQUIRED", "1")
	_, err := SelectProvider("software-sealed-dev", t.TempDir())
	if !errors.Is(err, ErrHSMRequired) {
		t.Fatalf("want ErrHSMRequired, got %v", err)
	}
}

func TestStubHSMAvailablePasses(t *testing.T) {
	t.Setenv("ERA_HSM_REQUIRED", "1")
	if err := EnforceHSMRequired(NewStubHSM(true)); err != nil {
		t.Fatal(err)
	}
}
