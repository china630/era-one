package proxy

import (
	"bytes"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"era/services/comms/mail-bridge/internal/upstream"
)

func TestEWSBodySizeLimit(t *testing.T) {
	router, _ := upstream.LoadFromEnv(upstream.StubBackend{})
	p := &EWS{Router: router}

	atLimit := bytes.Repeat([]byte("x"), MaxEWSBodyBytes)
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/ews/Exchange.asmx", bytes.NewReader(atLimit))
	req.Header.Set("SOAPAction", "FindFolder")
	p.ServeHTTP(rec, req)
	if rec.Code == http.StatusRequestEntityTooLarge {
		t.Fatalf("at-limit body must pass proxy read, got %d", rec.Code)
	}

	over := bytes.Repeat([]byte("y"), MaxEWSBodyBytes+1)
	rec = httptest.NewRecorder()
	req = httptest.NewRequest(http.MethodPost, "/ews/Exchange.asmx", bytes.NewReader(over))
	p.ServeHTTP(rec, req)
	if rec.Code != http.StatusRequestEntityTooLarge {
		t.Fatalf("over-limit want 413, got %d body=%s", rec.Code, rec.Body.String())
	}
	if !strings.Contains(rec.Body.String(), "100") {
		t.Fatalf("expected limit hint in body: %s", rec.Body.String())
	}
}

func TestCheckBodySize(t *testing.T) {
	if err := checkBodySize(MaxEWSBodyBytes); err != nil {
		t.Fatal(err)
	}
	if err := checkBodySize(MaxEWSBodyBytes + 1); err == nil {
		t.Fatal("expected error over limit")
	}
}
