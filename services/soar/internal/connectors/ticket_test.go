package connectors

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestTicketWebhookCreate(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			t.Fatalf("method %s", r.Method)
		}
		var body map[string]string
		_ = json.NewDecoder(r.Body).Decode(&body)
		if body["title"] != "APT" || body["case_id"] != "c1" {
			t.Fatalf("body %+v", body)
		}
		_ = json.NewEncoder(w).Encode(map[string]string{"id": "T-42"})
	}))
	defer srv.Close()

 wh := NewTicketWebhook(srv.URL)
	res, err := wh.Create("APT", "c1")
	if err != nil {
		t.Fatal(err)
	}
	if res.ExternalID != "T-42" {
		t.Fatalf("got %q", res.ExternalID)
	}
}

func TestIsolateArgAllowlist(t *testing.T) {
	h := &HostIsolator{ScriptPath: "relative.sh"}
	if _, err := h.Isolate("node-01"); err == nil || !strings.Contains(err.Error(), "rejected") {
		t.Fatalf("relative script: %v", err)
	}
	h.ScriptPath = "/opt/era/isolate.sh"
	if _, err := h.Isolate("node;id"); err == nil || !strings.Contains(err.Error(), "rejected") {
		t.Fatalf("node id: %v", err)
	}
	if _, err := h.Isolate("-n"); err == nil {
		t.Fatal("leading dash")
	}
	_, err := h.Isolate("node-01")
	if err == nil || strings.Contains(err.Error(), "rejected") {
		t.Fatalf("clean args should reach exec, got %v", err)
	}
}
