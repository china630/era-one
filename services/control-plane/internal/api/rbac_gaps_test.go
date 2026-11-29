package api

import (
	"bytes"
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"

	"era/services/control-plane/internal/rbac"
	"era/services/control-plane/internal/store"
	"era/services/platform/licensegate"
)

func TestRegisterViewerForbidden(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	st := store.NewMemory()
	srv := New(st, licensegate.DevAllEnabled())
	body := `{"agent_id":"a1","tenant_id":"t1","node_id":"n1","hostname":"h1","platform":"windows"}`
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/api/v1/assets/register", bytes.NewReader([]byte(body)))
	req.Header.Set("X-ERA-Role", string(rbac.RoleViewer))
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusForbidden {
		t.Fatalf("viewer register want 403, got %d", rec.Code)
	}
}

func TestRegisterBareAgentForbidden(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	t.Setenv("ERA_AGENT_TOKEN", "")
	st := store.NewMemory()
	srv := New(st, licensegate.DevAllEnabled())
	body := `{"agent_id":"a1","tenant_id":"t1","node_id":"n2","hostname":"h2","platform":"windows"}`
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/api/v1/assets/register", bytes.NewReader([]byte(body)))
	req.Header.Set("X-ERA-Role", string(rbac.RoleAgent))
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusForbidden {
		t.Fatalf("bare agent register want 403, got %d", rec.Code)
	}
}

func TestCaseGetAgentForbidden(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	st := store.NewMemory()
	c := &store.Case{ID: "c1", Title: "t", Status: "new", TenantID: "t1"}
	st.CreateCase(c)
	srv := New(st, licensegate.DevAllEnabled())
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodGet, "/api/v1/cases/c1", nil)
	req.Header.Set("X-ERA-Role", string(rbac.RoleAgent))
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusForbidden {
		t.Fatalf("agent case get want 403, got %d", rec.Code)
	}
}

func TestCMDBNetworkPOSTViewerForbidden(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	st := store.NewMemory()
	srv := New(st, licensegate.DevAllEnabled())
	body := `{"node_id":"n1","tenant_id":"t1","hostname":"h1"}`
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/api/v1/cmdb/network/assets", bytes.NewReader([]byte(body)))
	req.Header.Set("X-ERA-Role", string(rbac.RoleViewer))
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusForbidden {
		t.Fatalf("viewer CMDB POST want 403, got %d", rec.Code)
	}
}

func TestHybridGETAgentForbidden(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	srv := New(store.NewMemory(), licensegate.DevDefault())
	for _, path := range []string{"/api/v1/hybrid/policy", "/api/v1/hybrid/status"} {
		rec := httptest.NewRecorder()
		req := httptest.NewRequest(http.MethodGet, path, nil)
		req.Header.Set("X-ERA-Role", string(rbac.RoleAgent))
		srv.Routes().ServeHTTP(rec, req)
		if rec.Code != http.StatusForbidden {
			t.Fatalf("%s agent want 403, got %d", path, rec.Code)
		}
	}
}

func TestEditionProxyStripsClientTrustHeaders(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	var gotRole, gotTrusted string
	up := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		gotRole = r.Header.Get("X-ERA-Role")
		gotTrusted = r.Header.Get("X-ERA-Trusted-Proxy")
		w.WriteHeader(http.StatusNoContent)
	}))
	t.Cleanup(up.Close)
	t.Setenv("ERA_SOAR_URL", up.URL)

	srv := New(store.NewMemory(), licensegate.DevDefault())
	req := httptest.NewRequest(http.MethodGet, "/api/x/soar/healthz", nil)
	req.Header.Set("X-ERA-Role", string(rbac.RoleViewer))
	req.Header.Set("X-ERA-Trusted-Proxy", "evil") // must be replaced by BFF
	rec := httptest.NewRecorder()
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusNoContent {
		body, _ := io.ReadAll(rec.Body)
		t.Fatalf("proxy status %d body %s", rec.Code, body)
	}
	if gotRole != string(rbac.RoleViewer) {
		t.Fatalf("upstream role want viewer, got %q", gotRole)
	}
	if gotTrusted != "1" {
		t.Fatalf("upstream Trusted-Proxy must be BFF-set 1, got %q", gotTrusted)
	}
}

func TestShellModulesNilGateStrictDenies(t *testing.T) {
	t.Setenv("ERA_RBAC_TRUST", "dev")
	t.Setenv("ERA_LICENSE_STRICT", "1")
	srv := New(store.NewMemory(), nil)
	req := httptest.NewRequest(http.MethodGet, "/api/v1/shell/config", nil)
	rec := httptest.NewRecorder()
	srv.Routes().ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("shell config %d", rec.Code)
	}
	var resp struct {
		Modules map[string]bool `json:"modules"`
	}
	if err := json.NewDecoder(rec.Body).Decode(&resp); err != nil {
		t.Fatal(err)
	}
	if resp.Modules["vm"] {
		t.Fatal("nil Gate + StrictMode must not enable modules")
	}
}
