package oidc_test

import (
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"testing"

	"era/services/platform/internal/oidc"
)

func TestDiscovery(t *testing.T) {
	s, err := oidc.NewServer("http://test", []byte("secret"), "")
	if err != nil {
		t.Fatal(err)
	}
	mux := http.NewServeMux()
	s.Register(mux)
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodGet, "/.well-known/openid-configuration", nil)
	mux.ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("status %d", rec.Code)
	}
	if !contains(rec.Body.String(), "authorization_endpoint") {
		t.Fatal("missing discovery fields")
	}
}

func TestLoginSubmitRedirectAllowlist(t *testing.T) {
	s, err := oidc.NewServer("http://test", []byte("secret"), "")
	if err != nil {
		t.Fatal(err)
	}
	mux := http.NewServeMux()
	s.Register(mux)

	post := func(redirectURI string) *httptest.ResponseRecorder {
		q := url.Values{
			"client_id":             {"era-webmail"},
			"redirect_uri":          {redirectURI},
			"code_challenge":        {"abc"},
			"code_challenge_method": {"S256"},
		}
		body := url.Values{"email": {"alice@mail.gov.az"}, "password": {"1234"}}
		req := httptest.NewRequest(http.MethodPost, "/oauth2/login/submit?"+q.Encode(), strings.NewReader(body.Encode()))
		req.Header.Set("Content-Type", "application/x-www-form-urlencoded")
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)
		return rec
	}

	bad := post("https://evil.example/steal")
	if bad.Code != http.StatusBadRequest || bad.Header().Get("Location") != "" {
		t.Fatalf("unregistered: %d loc %q", bad.Code, bad.Header().Get("Location"))
	}
	ok := post("http://127.0.0.1:8180/mail/callback")
	if ok.Code != http.StatusFound {
		t.Fatalf("allowlisted: %d body %s", ok.Code, ok.Body.String())
	}
	loc := ok.Header().Get("Location")
	if !strings.HasPrefix(loc, "http://127.0.0.1:8180/mail/callback?") || !strings.Contains(loc, "code=") {
		t.Fatalf("location %q", loc)
	}
}

func TestPKCEPair(t *testing.T) {
	v, c := oidc.NewPKCEVerifier()
	if v == "" || c == "" || v == c {
		t.Fatal("pkce pair invalid")
	}
}

func contains(s, sub string) bool {
	return len(s) >= len(sub) && (s == sub || len(sub) == 0 || index(s, sub) >= 0)
}

func index(s, sub string) int {
	for i := 0; i+len(sub) <= len(s); i++ {
		if s[i:i+len(sub)] == sub {
			return i
		}
	}
	return -1
}
