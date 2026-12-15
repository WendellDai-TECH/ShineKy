// @__NO_SIDE_EFFECTS__
function ps(e) {
  const t = /* @__PURE__ */ Object.create(null);
  for (const n of e.split(",")) t[n] = 1;
  return (n) => n in t;
}
const Re = process.env.NODE_ENV !== "production" ? Object.freeze({}) : {}, ds = process.env.NODE_ENV !== "production" ? Object.freeze([]) : [], ye = () => {
}, hs = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && // uppercase letter
(e.charCodeAt(2) > 122 || e.charCodeAt(2) < 97), _s = (e) => e.startsWith("onUpdate:"), P = Object.assign, gs = (e, t) => {
  const n = e.indexOf(t);
  n > -1 && e.splice(n, 1);
}, ms = Object.prototype.hasOwnProperty, et = (e, t) => ms.call(e, t), b = Array.isArray, be = (e) => pt(e) === "[object Map]", mn = (e) => pt(e) === "[object Set]", N = (e) => typeof e == "function", U = (e) => typeof e == "string", ge = (e) => typeof e == "symbol", T = (e) => e !== null && typeof e == "object", vs = (e) => (T(e) || N(e)) && N(e.then) && N(e.catch), vn = Object.prototype.toString, pt = (e) => vn.call(e), yn = (e) => pt(e).slice(8, -1), bn = (e) => pt(e) === "[object Object]", Pt = (e) => U(e) && e !== "NaN" && e[0] !== "-" && "" + parseInt(e, 10) === e, ys = 1e4, En = (e) => {
  let t = /* @__PURE__ */ Object.create(null), n = 0;
  return ((s) => {
    const r = t[s];
    return r !== void 0 ? r : (++n > ys && (t = /* @__PURE__ */ Object.create(null), n = 1), t[s] = e(s));
  });
}, wn = /* @__PURE__ */ En((e) => e.charAt(0).toUpperCase() + e.slice(1)), bs = /* @__PURE__ */ En((e) => e ? `on${wn(e)}` : ""), ee = (e, t) => !Object.is(e, t), Es = (e, ...t) => {
  for (let n = 0; n < e.length; n++)
    e[n](...t);
}, ws = (e, t, n, s = !1) => {
  Object.defineProperty(e, t, {
    configurable: !0,
    enumerable: !1,
    writable: s,
    value: n
  });
}, Nn = (e) => {
  const t = parseFloat(e);
  return isNaN(t) ? e : t;
};
let Xt;
const dt = () => Xt || (Xt = typeof globalThis < "u" ? globalThis : typeof self < "u" ? self : typeof window < "u" ? window : typeof global < "u" ? global : {});
function Mt(e) {
  if (b(e)) {
    const t = {};
    for (let n = 0; n < e.length; n++) {
      const s = e[n], r = U(s) ? Os(s) : Mt(s);
      if (r)
        for (const o in r)
          t[o] = r[o];
    }
    return t;
  } else if (U(e) || T(e))
    return e;
}
const Ns = /;(?![^(]*\))/g, Ss = /:([^]+)/, xs = /"(?:[^"\\]|\\[^])*"|'(?:[^'\\]|\\[^])*'|\\[^]|\/\*[^]*?\*\//g;
function Os(e) {
  const t = {};
  return e.replace(xs, (n) => n.startsWith("/*") ? "" : n).split(Ns).forEach((n) => {
    if (n) {
      const s = n.split(Ss);
      s.length > 1 && (t[s[0].trim()] = s[1].trim());
    }
  }), t;
}
function ht(e) {
  let t = "";
  if (U(e))
    t = e;
  else if (b(e))
    for (let n = 0; n < e.length; n++) {
      const s = ht(e[n]);
      s && (t += s + " ");
    }
  else if (T(e))
    for (const n in e)
      e[n] && (t += n + " ");
  return t.trim();
}
const Sn = (e) => !!(e && e.__v_isRef === !0), W = (e) => U(e) ? e : e == null ? "" : b(e) || T(e) && (e.toString === vn || !N(e.toString)) ? Sn(e) ? W(e.value) : JSON.stringify(e, xn, 2) : String(e), xn = (e, t) => Sn(t) ? xn(e, t.value) : be(t) ? {
  [`Map(${t.size})`]: [...t.entries()].reduce(
    (n, [s, r], o) => (n[vt(s, o) + " =>"] = r, n),
    {}
  )
} : mn(t) ? {
  [`Set(${t.size})`]: [...t.values()].map((n) => vt(n))
} : ge(t) ? vt(t) : T(t) && !b(t) && !bn(t) ? String(t) : t, vt = (e, t = "") => {
  var n;
  return (
    // Symbol.description in es2019+ so we need to cast here to pass
    // the lib: es2016 check
    ge(e) ? `Symbol(${(n = e.description) != null ? n : t})` : e
  );
};
function Y(e, ...t) {
  console.warn(`[Vue warn] ${e}`, ...t);
}
let V;
class Ds {
  // TODO isolatedDeclarations "__v_skip"
  constructor(t = !1) {
    this.detached = t, this._active = !0, this._on = 0, this.effects = [], this.cleanups = [], this._isPaused = !1, this._warnOnRun = !0, this.__v_skip = !0, !t && V && (V.active ? (this.parent = V, this.index = (V.scopes || (V.scopes = [])).push(
      this
    ) - 1) : (this._active = !1, this._warnOnRun = !1));
  }
  get active() {
    return this._active;
  }
  pause() {
    if (this._active) {
      this._isPaused = !0;
      let t, n;
      if (this.scopes) {
        const s = this.scopes.slice();
        for (t = 0, n = s.length; t < n; t++)
          s[t].pause();
      }
      for (t = 0, n = this.effects.length; t < n; t++)
        this.effects[t].pause();
    }
  }
  /**
   * Resumes the effect scope, including all child scopes and effects.
   */
  resume() {
    if (this._active && this._isPaused) {
      this._isPaused = !1;
      let t, n;
      if (this.scopes) {
        const r = this.scopes.slice();
        for (t = 0, n = r.length; t < n; t++)
          r[t].resume();
      }
      const s = this.effects.slice();
      for (t = 0, n = s.length; t < n; t++)
        s[t].resume();
    }
  }
  run(t) {
    if (this._active) {
      const n = V;
      try {
        return V = this, t();
      } finally {
        V = n;
      }
    } else process.env.NODE_ENV !== "production" && this._warnOnRun && Y("cannot run an inactive effect scope.");
  }
  /**
   * This should only be called on non-detached scopes
   * @internal
   */
  on() {
    ++this._on === 1 && (this.prevScope = V, V = this);
  }
  /**
   * This should only be called on non-detached scopes
   * @internal
   */
  off() {
    if (this._on > 0 && --this._on === 0) {
      if (V === this)
        V = this.prevScope;
      else {
        let t = V;
        for (; t; ) {
          if (t.prevScope === this) {
            t.prevScope = this.prevScope;
            break;
          }
          t = t.prevScope;
        }
      }
      this.prevScope = void 0;
    }
  }
  stop(t) {
    if (this._active) {
      this._active = !1;
      let n, s;
      for (n = 0, s = this.effects.length; n < s; n++)
        this.effects[n].stop();
      for (this.effects.length = 0, n = 0, s = this.cleanups.length; n < s; n++)
        this.cleanups[n]();
      if (this.cleanups.length = 0, this.scopes) {
        const r = this.scopes.slice();
        for (n = 0, s = r.length; n < s; n++)
          r[n].stop(!0);
        this.scopes.length = 0;
      }
      if (!this.detached && this.parent && !t) {
        const r = this.parent.scopes.pop();
        r && r !== this && (this.parent.scopes[this.index] = r, r.index = this.index);
      }
      this.parent = void 0;
    }
  }
}
function On() {
  return V;
}
function Dn(e, t = !1) {
  V ? V.active ? V.cleanups.push(e) : e() : process.env.NODE_ENV !== "production" && !t && Y(
    "onScopeDispose() is called when there is no active effect scope to be associated with."
  );
}
let y;
const yt = /* @__PURE__ */ new WeakSet();
class Vs {
  constructor(t) {
    this.fn = t, this.deps = void 0, this.depsTail = void 0, this.flags = 5, this.next = void 0, this.cleanup = void 0, this.scheduler = void 0, V && (V.active ? V.effects.push(this) : this.flags &= -2);
  }
  pause() {
    this.flags |= 64;
  }
  resume() {
    this.flags & 64 && (this.flags &= -65, yt.has(this) && (yt.delete(this), this.trigger()));
  }
  /**
   * @internal
   */
  notify() {
    this.flags & 2 && !(this.flags & 32) || this.flags & 8 || Tn(this);
  }
  run() {
    if (!(this.flags & 1))
      return this.fn();
    this.flags |= 2, Qt(this), Rn(this);
    const t = y, n = X;
    y = this, X = !0;
    try {
      return this.fn();
    } finally {
      process.env.NODE_ENV !== "production" && y !== this && Y(
        "Active effect was not restored correctly - this is likely a Vue internal bug."
      ), kn(this), y = t, X = n, this.flags &= -3;
    }
  }
  stop() {
    if (this.flags & 1) {
      for (let t = this.deps; t; t = t.nextDep)
        jt(t);
      this.deps = this.depsTail = void 0, Qt(this), this.onStop && this.onStop(), this.flags &= -2;
    }
  }
  trigger() {
    this.flags & 64 ? yt.add(this) : this.scheduler ? this.scheduler() : this.runIfDirty();
  }
  /**
   * @internal
   */
  runIfDirty() {
    Ot(this) && this.run();
  }
  get dirty() {
    return Ot(this);
  }
}
let Vn = 0, He, je;
function Tn(e, t = !1) {
  if (e.flags |= 8, t) {
    e.next = je, je = e;
    return;
  }
  e.next = He, He = e;
}
function Ft() {
  Vn++;
}
function Ht() {
  if (--Vn > 0)
    return;
  if (je) {
    let t = je;
    for (je = void 0; t; ) {
      const n = t.next;
      t.next = void 0, t.flags &= -9, t = n;
    }
  }
  let e;
  for (; He; ) {
    let t = He;
    for (He = void 0; t; ) {
      const n = t.next;
      if (t.next = void 0, t.flags &= -9, t.flags & 1)
        try {
          t.trigger();
        } catch (s) {
          e || (e = s);
        }
      t = n;
    }
  }
  if (e) throw e;
}
function Rn(e) {
  for (let t = e.deps; t; t = t.nextDep)
    t.version = -1, t.prevActiveLink = t.dep.activeLink, t.dep.activeLink = t;
}
function kn(e) {
  let t, n = e.depsTail, s = n;
  for (; s; ) {
    const r = s.prevDep;
    s.version === -1 ? (s === n && (n = r), jt(s), Ts(s)) : t = s, s.dep.activeLink = s.prevActiveLink, s.prevActiveLink = void 0, s = r;
  }
  e.deps = t, e.depsTail = n;
}
function Ot(e) {
  for (let t = e.deps; t; t = t.nextDep)
    if (t.dep.version !== t.version || t.dep.computed && (Cn(t.dep.computed) || t.dep.version !== t.version))
      return !0;
  return !!e._dirty;
}
function Cn(e) {
  if (e.flags & 4 && !(e.flags & 16) || (e.flags &= -17, e.globalVersion === Le) || (e.globalVersion = Le, !e.isSSR && e.flags & 128 && (!e.deps && !e._dirty || !Ot(e))))
    return;
  e.flags |= 2;
  const t = e.dep, n = y, s = X;
  y = e, X = !0;
  try {
    Rn(e);
    const r = e.fn(e._value);
    (t.version === 0 || ee(r, e._value)) && (e.flags |= 128, e._value = r, t.version++);
  } catch (r) {
    throw t.version++, r;
  } finally {
    y = n, X = s, kn(e), e.flags &= -3;
  }
}
function jt(e, t = !1) {
  const { dep: n, prevSub: s, nextSub: r } = e;
  if (s && (s.nextSub = r, e.prevSub = void 0), r && (r.prevSub = s, e.nextSub = void 0), process.env.NODE_ENV !== "production" && n.subsHead === e && (n.subsHead = r), n.subs === e && (n.subs = s, !s && n.computed)) {
    n.computed.flags &= -5;
    for (let o = n.computed.deps; o; o = o.nextDep)
      jt(o, !0);
  }
  !t && !--n.sc && n.map && n.map.delete(n.key);
}
function Ts(e) {
  const { prevDep: t, nextDep: n } = e;
  t && (t.nextDep = n, e.prevDep = void 0), n && (n.prevDep = t, e.nextDep = void 0);
}
let X = !0;
const In = [];
function Ne() {
  In.push(X), X = !1;
}
function Se() {
  const e = In.pop();
  X = e === void 0 ? !0 : e;
}
function Qt(e) {
  const { cleanup: t } = e;
  if (e.cleanup = void 0, t) {
    const n = y;
    y = void 0;
    try {
      t();
    } finally {
      y = n;
    }
  }
}
let Le = 0;
class Rs {
  constructor(t, n) {
    this.sub = t, this.dep = n, this.version = n.version, this.nextDep = this.prevDep = this.nextSub = this.prevSub = this.prevActiveLink = void 0;
  }
}
class Lt {
  // TODO isolatedDeclarations "__v_skip"
  constructor(t) {
    this.computed = t, this.version = 0, this.activeLink = void 0, this.subs = void 0, this.map = void 0, this.key = void 0, this.sc = 0, this.__v_skip = !0, process.env.NODE_ENV !== "production" && (this.subsHead = void 0);
  }
  track(t) {
    if (!y || !X || y === this.computed)
      return;
    let n = this.activeLink;
    if (n === void 0 || n.sub !== y)
      n = this.activeLink = new Rs(y, this), y.deps ? (n.prevDep = y.depsTail, y.depsTail.nextDep = n, y.depsTail = n) : y.deps = y.depsTail = n, $n(n);
    else if (n.version === -1 && (n.version = this.version, n.nextDep)) {
      const s = n.nextDep;
      s.prevDep = n.prevDep, n.prevDep && (n.prevDep.nextDep = s), n.prevDep = y.depsTail, n.nextDep = void 0, y.depsTail.nextDep = n, y.depsTail = n, y.deps === n && (y.deps = s);
    }
    return process.env.NODE_ENV !== "production" && y.onTrack && y.onTrack(
      P(
        {
          effect: y
        },
        t
      )
    ), n;
  }
  trigger(t) {
    this.version++, Le++, this.notify(t);
  }
  notify(t) {
    Ft();
    try {
      if (process.env.NODE_ENV !== "production")
        for (let n = this.subsHead; n; n = n.nextSub)
          n.sub.onTrigger && !(n.sub.flags & 8) && n.sub.onTrigger(
            P(
              {
                effect: n.sub
              },
              t
            )
          );
      for (let n = this.subs; n; n = n.prevSub)
        n.sub.notify() && n.sub.dep.notify();
    } finally {
      Ht();
    }
  }
}
function $n(e) {
  if (e.dep.sc++, e.sub.flags & 4) {
    const t = e.dep.computed;
    if (t && !e.dep.subs) {
      t.flags |= 20;
      for (let s = t.deps; s; s = s.nextDep)
        $n(s);
    }
    const n = e.dep.subs;
    n !== e && (e.prevSub = n, n && (n.nextSub = e)), process.env.NODE_ENV !== "production" && e.dep.subsHead === void 0 && (e.dep.subsHead = e), e.dep.subs = e;
  }
}
const Dt = /* @__PURE__ */ new WeakMap(), Ee = /* @__PURE__ */ Symbol(
  process.env.NODE_ENV !== "production" ? "Object iterate" : ""
), Vt = /* @__PURE__ */ Symbol(
  process.env.NODE_ENV !== "production" ? "Map keys iterate" : ""
), ke = /* @__PURE__ */ Symbol(
  process.env.NODE_ENV !== "production" ? "Array iterate" : ""
);
function H(e, t, n) {
  if (X && y) {
    let s = Dt.get(e);
    s || Dt.set(e, s = /* @__PURE__ */ new Map());
    let r = s.get(n);
    r || (s.set(n, r = new Lt()), r.map = s, r.key = n), process.env.NODE_ENV !== "production" ? r.track({
      target: e,
      type: t,
      key: n
    }) : r.track();
  }
}
function pe(e, t, n, s, r, o) {
  const i = Dt.get(e);
  if (!i) {
    Le++;
    return;
  }
  const c = (l) => {
    l && (process.env.NODE_ENV !== "production" ? l.trigger({
      target: e,
      type: t,
      key: n,
      newValue: s,
      oldValue: r,
      oldTarget: o
    }) : l.trigger());
  };
  if (Ft(), t === "clear")
    i.forEach(c);
  else {
    const l = b(e), u = l && Pt(n);
    if (l && n === "length") {
      const f = Number(s);
      i.forEach((a, p) => {
        (p === "length" || p === ke || !ge(p) && p >= f) && c(a);
      });
    } else
      switch ((n !== void 0 || i.has(void 0)) && c(i.get(n)), u && c(i.get(ke)), t) {
        case "add":
          l ? u && c(i.get("length")) : (c(i.get(Ee)), be(e) && c(i.get(Vt)));
          break;
        case "delete":
          l || (c(i.get(Ee)), be(e) && c(i.get(Vt)));
          break;
        case "set":
          be(e) && c(i.get(Ee));
          break;
      }
  }
  Ht();
}
function Oe(e) {
  const t = /* @__PURE__ */ _(e);
  return t === e || (H(t, "iterate", ke), /* @__PURE__ */ $(e)) ? t : /* @__PURE__ */ z(e) ? /* @__PURE__ */ te(e) ? t.map((n) => _e(B(n))) : t.map(_e) : t.map(B);
}
function _t(e) {
  return H(e = /* @__PURE__ */ _(e), "iterate", ke), e;
}
const ks = (e) => _e(B(e));
function ie(e) {
  return /* @__PURE__ */ z(e) ? /* @__PURE__ */ te(e) ? ks : _e : B;
}
const Cs = {
  __proto__: null,
  [Symbol.iterator]() {
    return bt(this, Symbol.iterator, ie(this));
  },
  concat(...e) {
    return Oe(this).concat(
      ...e.map((t) => b(t) ? Oe(t) : t)
    );
  },
  entries() {
    const e = ie(this);
    return bt(this, "entries", (t) => (t[1] = e(t[1]), t));
  },
  every(e, t) {
    return re(this, "every", e, t, void 0, arguments);
  },
  filter(e, t) {
    return re(
      this,
      "filter",
      e,
      t,
      (n) => n.map(ie(this)),
      arguments
    );
  },
  find(e, t) {
    return re(
      this,
      "find",
      e,
      t,
      // only the found item is wrapped, so read the flags only then
      (n) => ie(this)(n),
      arguments
    );
  },
  findIndex(e, t) {
    return re(this, "findIndex", e, t, void 0, arguments);
  },
  findLast(e, t) {
    return re(
      this,
      "findLast",
      e,
      t,
      // only the found item is wrapped, so read the flags only then
      (n) => ie(this)(n),
      arguments
    );
  },
  findLastIndex(e, t) {
    return re(this, "findLastIndex", e, t, void 0, arguments);
  },
  // flat, flatMap could benefit from ARRAY_ITERATE but are not straight-forward to implement
  forEach(e, t) {
    return re(this, "forEach", e, t, void 0, arguments);
  },
  includes(...e) {
    return Et(this, "includes", e);
  },
  indexOf(...e) {
    return Et(this, "indexOf", e);
  },
  join(e) {
    return Oe(this).join(e);
  },
  // keys() iterator only reads `length`, no optimization required
  lastIndexOf(...e) {
    return Et(this, "lastIndexOf", e);
  },
  map(e, t) {
    return re(this, "map", e, t, void 0, arguments);
  },
  pop() {
    return Ae(this, "pop");
  },
  push(...e) {
    return Ae(this, "push", e);
  },
  reduce(e, ...t) {
    return en(this, "reduce", e, t);
  },
  reduceRight(e, ...t) {
    return en(this, "reduceRight", e, t);
  },
  shift() {
    return Ae(this, "shift");
  },
  // slice could use ARRAY_ITERATE but also seems to beg for range tracking
  some(e, t) {
    return re(this, "some", e, t, void 0, arguments);
  },
  splice(...e) {
    return Ae(this, "splice", e);
  },
  toReversed() {
    return Oe(this).toReversed();
  },
  toSorted(e) {
    return Oe(this).toSorted(e);
  },
  toSpliced(...e) {
    return Oe(this).toSpliced(...e);
  },
  unshift(...e) {
    return Ae(this, "unshift", e);
  },
  values() {
    return bt(this, "values", ie(this));
  }
};
function bt(e, t, n) {
  const s = _t(e), r = s[t], o = r.call(s);
  if (s !== e && !/* @__PURE__ */ $(e)) {
    if (o[Symbol.toStringTag] === "Array Iterator") {
      const i = Object.create(Object.getPrototypeOf(o));
      return i.next = () => Zt(o.next(), n), r !== An[t] && Object.defineProperties(i, {
        return: {
          get() {
            const c = o.return;
            return typeof c == "function" ? c.bind(o) : c;
          }
        },
        throw: {
          get() {
            const c = o.throw;
            return typeof c == "function" ? c.bind(o) : c;
          }
        }
      }), i;
    }
    o._next = o.next, o.next = () => Zt(o._next(), n);
  }
  return o;
}
function Zt(e, t) {
  return e.done || (e.value = t(e.value)), e;
}
const An = Array.prototype;
function re(e, t, n, s, r, o) {
  const i = _t(e), c = i !== e && !/* @__PURE__ */ $(e), l = i[t];
  if (l !== An[t]) {
    const a = l.apply(e, o);
    return c ? B(a) : a;
  }
  let u = n;
  if (i !== e)
    if (c) {
      const a = ie(e);
      u = function(p, g) {
        return n.call(this, a(p), g, e);
      };
    } else n.length > 2 && (u = function(a, p) {
      return n.call(this, a, p, e);
    });
  const f = l.call(i, u, s);
  return c && r ? r(f) : f;
}
function en(e, t, n, s) {
  const r = _t(e), o = r !== e && !/* @__PURE__ */ $(e);
  let i = n, c = !1;
  if (r !== e)
    if (o) {
      const u = ie(e);
      c = s.length === 0, i = function(f, a, p) {
        return c && (c = !1, f = u(f)), n.call(this, f, u(a), p, e);
      };
    } else n.length > 3 && (i = function(u, f, a) {
      return n.call(this, u, f, a, e);
    });
  const l = r[t](i, ...s);
  return c ? ie(e)(l) : l;
}
function Et(e, t, n) {
  const s = /* @__PURE__ */ _(e);
  H(s, "iterate", ke);
  const r = s[t](...n);
  return (r === -1 || r === !1) && /* @__PURE__ */ tt(n[0]) ? (n[0] = /* @__PURE__ */ _(n[0]), s[t](...n)) : r;
}
function Ae(e, t, n = []) {
  Ne(), Ft();
  const s = (/* @__PURE__ */ _(e))[t].apply(e, n);
  return Ht(), Se(), s;
}
const Is = /* @__PURE__ */ ps("__proto__,__v_isRef,__isVue"), Pn = /* @__PURE__ */ new Set(
  /* @__PURE__ */ Object.getOwnPropertyNames(Symbol).filter((e) => e !== "arguments" && e !== "caller").map((e) => Symbol[e]).filter(ge)
);
function $s(e) {
  ge(e) || (e = String(e));
  const t = /* @__PURE__ */ _(this);
  return H(t, "has", e), t.hasOwnProperty(e);
}
class Mn {
  constructor(t = !1, n = !1) {
    this._isReadonly = t, this._isShallow = n;
  }
  get(t, n, s) {
    if (n === "__v_skip") return t.__v_skip;
    const r = this._isReadonly, o = this._isShallow;
    if (n === "__v_isReactive")
      return !r;
    if (n === "__v_isReadonly")
      return r;
    if (n === "__v_isShallow")
      return o;
    if (n === "__v_raw")
      return s === (r ? o ? Ln : jn : o ? Us : Hn).get(t) || // receiver is not the reactive proxy, but has the same prototype
      // this means the receiver is a user proxy of the reactive proxy
      Object.getPrototypeOf(t) === Object.getPrototypeOf(s) ? t : void 0;
    const i = b(t);
    if (!r) {
      let l;
      if (i && (l = Cs[n]))
        return l;
      if (n === "hasOwnProperty")
        return $s;
    }
    const c = Reflect.get(
      t,
      n,
      // if this is a proxy wrapping a ref, return methods using the raw ref
      // as receiver so that we don't have to call `toRaw` on the ref in all
      // its class methods
      /* @__PURE__ */ A(t) ? t : s
    );
    if ((ge(n) ? Pn.has(n) : Is(n)) || (r || H(t, "get", n), o))
      return c;
    if (/* @__PURE__ */ A(c)) {
      const l = i && Pt(n) ? c : c.value;
      return r && T(l) ? /* @__PURE__ */ Rt(l) : l;
    }
    return T(c) ? r ? /* @__PURE__ */ Rt(c) : /* @__PURE__ */ Wn(c) : c;
  }
}
class As extends Mn {
  constructor(t = !1) {
    super(!1, t);
  }
  set(t, n, s, r) {
    let o = t[n];
    const i = b(t) && Pt(n);
    if (!this._isShallow) {
      const u = /* @__PURE__ */ z(o);
      if (!/* @__PURE__ */ $(s) && !/* @__PURE__ */ z(s) && (o = /* @__PURE__ */ _(o), s = /* @__PURE__ */ _(s)), !i && /* @__PURE__ */ A(o) && !/* @__PURE__ */ A(s))
        return u ? (process.env.NODE_ENV !== "production" && Y(
          `Set operation on key "${String(n)}" failed: target is readonly.`,
          t[n]
        ), !0) : (o.value = s, !0);
    }
    const c = i ? Number(n) < t.length : et(t, n), l = Reflect.set(
      t,
      n,
      s,
      /* @__PURE__ */ A(t) ? t : r
    );
    return t === /* @__PURE__ */ _(r) && l && (c ? ee(s, o) && pe(t, "set", n, s, o) : pe(t, "add", n, s)), l;
  }
  deleteProperty(t, n) {
    const s = et(t, n), r = t[n], o = Reflect.deleteProperty(t, n);
    return o && s && pe(t, "delete", n, void 0, r), o;
  }
  has(t, n) {
    const s = Reflect.has(t, n);
    return (!ge(n) || !Pn.has(n)) && H(t, "has", n), s;
  }
  ownKeys(t) {
    return H(
      t,
      "iterate",
      b(t) ? "length" : Ee
    ), Reflect.ownKeys(t);
  }
}
class Fn extends Mn {
  constructor(t = !1) {
    super(!0, t);
  }
  set(t, n) {
    return process.env.NODE_ENV !== "production" && Y(
      `Set operation on key "${String(n)}" failed: target is readonly.`,
      t
    ), !0;
  }
  deleteProperty(t, n) {
    return process.env.NODE_ENV !== "production" && Y(
      `Delete operation on key "${String(n)}" failed: target is readonly.`,
      t
    ), !0;
  }
}
const Ps = /* @__PURE__ */ new As(), Ms = /* @__PURE__ */ new Fn(), Fs = /* @__PURE__ */ new Fn(!0), Tt = (e) => e, ze = (e) => Reflect.getPrototypeOf(e);
function Hs(e, t, n) {
  return function(...s) {
    const r = this.__v_raw, o = /* @__PURE__ */ _(r), i = be(o), c = e === "entries" || e === Symbol.iterator && i, l = e === "keys" && i, u = r[e](...s), f = n ? Tt : t ? _e : B;
    return !t && H(
      o,
      "iterate",
      l ? Vt : Ee
    ), P(
      // inheriting all iterator properties
      Object.create(u),
      {
        // iterator protocol
        next() {
          const { value: a, done: p } = u.next();
          return p ? { value: a, done: p } : {
            value: c ? [f(a[0]), f(a[1])] : f(a),
            done: p
          };
        }
      }
    );
  };
}
function Be(e) {
  return function(...t) {
    if (process.env.NODE_ENV !== "production") {
      const n = t[0] ? `on key "${t[0]}" ` : "";
      Y(
        `${wn(e)} operation ${n}failed: target is readonly.`,
        /* @__PURE__ */ _(this)
      );
    }
    return e === "delete" ? !1 : e === "clear" ? void 0 : this;
  };
}
function js(e, t) {
  const n = {
    get(r) {
      const o = this.__v_raw, i = /* @__PURE__ */ _(o), c = /* @__PURE__ */ _(r);
      e || (ee(r, c) && H(i, "get", r), H(i, "get", c));
      const { has: l } = ze(i), u = t ? Tt : e ? _e : B;
      if (l.call(i, r))
        return u(o.get(r));
      if (l.call(i, c))
        return u(o.get(c));
      o !== i && o.get(r);
    },
    get size() {
      const r = this.__v_raw;
      return !e && H(/* @__PURE__ */ _(r), "iterate", Ee), r.size;
    },
    has(r) {
      const o = this.__v_raw, i = /* @__PURE__ */ _(o), c = /* @__PURE__ */ _(r);
      return e || (ee(r, c) && H(i, "has", r), H(i, "has", c)), r === c ? o.has(r) : o.has(r) || o.has(c);
    },
    forEach(r, o) {
      const i = this, c = i.__v_raw, l = /* @__PURE__ */ _(c), u = t ? Tt : e ? _e : B;
      return !e && H(l, "iterate", Ee), c.forEach((f, a) => r.call(o, u(f), u(a), i));
    }
  };
  return P(
    n,
    e ? {
      add: Be("add"),
      set: Be("set"),
      delete: Be("delete"),
      clear: Be("clear")
    } : {
      add(r) {
        const o = /* @__PURE__ */ _(this), i = ze(o), c = /* @__PURE__ */ _(r), l = !t && !/* @__PURE__ */ $(r) && !/* @__PURE__ */ z(r) ? c : r;
        return i.has.call(o, l) || ee(r, l) && i.has.call(o, r) || ee(c, l) && i.has.call(o, c) || (o.add(l), pe(o, "add", l, l)), this;
      },
      set(r, o) {
        !t && !/* @__PURE__ */ $(o) && !/* @__PURE__ */ z(o) && (o = /* @__PURE__ */ _(o));
        const i = /* @__PURE__ */ _(this), { has: c, get: l } = ze(i);
        let u = c.call(i, r);
        u ? process.env.NODE_ENV !== "production" && tn(i, c, r) : (r = /* @__PURE__ */ _(r), u = c.call(i, r));
        const f = l.call(i, r);
        return i.set(r, o), u ? ee(o, f) && pe(i, "set", r, o, f) : pe(i, "add", r, o), this;
      },
      delete(r) {
        const o = /* @__PURE__ */ _(this), { has: i, get: c } = ze(o);
        let l = i.call(o, r);
        l ? process.env.NODE_ENV !== "production" && tn(o, i, r) : (r = /* @__PURE__ */ _(r), l = i.call(o, r));
        const u = c ? c.call(o, r) : void 0, f = o.delete(r);
        return l && pe(o, "delete", r, void 0, u), f;
      },
      clear() {
        const r = /* @__PURE__ */ _(this), o = r.size !== 0, i = process.env.NODE_ENV !== "production" ? be(r) ? new Map(r) : new Set(r) : void 0, c = r.clear();
        return o && pe(
          r,
          "clear",
          void 0,
          void 0,
          i
        ), c;
      }
    }
  ), [
    "keys",
    "values",
    "entries",
    Symbol.iterator
  ].forEach((r) => {
    n[r] = Hs(r, e, t);
  }), n;
}
function Wt(e, t) {
  const n = js(e, t);
  return (s, r, o) => r === "__v_isReactive" ? !e : r === "__v_isReadonly" ? e : r === "__v_isShallow" ? t : r === "__v_raw" ? s : Reflect.get(
    et(n, r) && r in s ? n : s,
    r,
    o
  );
}
const Ls = {
  get: /* @__PURE__ */ Wt(!1, !1)
}, Ws = {
  get: /* @__PURE__ */ Wt(!0, !1)
}, Ks = {
  get: /* @__PURE__ */ Wt(!0, !0)
};
function tn(e, t, n) {
  const s = /* @__PURE__ */ _(n);
  if (s !== n && t.call(e, s)) {
    const r = yn(e);
    Y(
      `Reactive ${r} contains both the raw and reactive versions of the same object${r === "Map" ? " as keys" : ""}, which can lead to inconsistencies. Avoid differentiating between the raw and reactive versions of an object and only use the reactive version if possible.`
    );
  }
}
const Hn = /* @__PURE__ */ new WeakMap(), Us = /* @__PURE__ */ new WeakMap(), jn = /* @__PURE__ */ new WeakMap(), Ln = /* @__PURE__ */ new WeakMap();
function zs(e) {
  switch (e) {
    case "Object":
    case "Array":
      return 1;
    case "Map":
    case "Set":
    case "WeakMap":
    case "WeakSet":
      return 2;
    default:
      return 0;
  }
}
// @__NO_SIDE_EFFECTS__
function Wn(e) {
  return /* @__PURE__ */ z(e) ? e : Kt(
    e,
    !1,
    Ps,
    Ls,
    Hn
  );
}
// @__NO_SIDE_EFFECTS__
function Rt(e) {
  return Kt(
    e,
    !0,
    Ms,
    Ws,
    jn
  );
}
// @__NO_SIDE_EFFECTS__
function Je(e) {
  return Kt(
    e,
    !0,
    Fs,
    Ks,
    Ln
  );
}
function Kt(e, t, n, s, r) {
  if (!T(e))
    return process.env.NODE_ENV !== "production" && Y(
      `value cannot be made ${t ? "readonly" : "reactive"}: ${String(
        e
      )}`
    ), e;
  if (e.__v_raw && !(t && e.__v_isReactive) || e.__v_skip || !Object.isExtensible(e))
    return e;
  const o = r.get(e);
  if (o)
    return o;
  const i = zs(yn(e));
  if (i === 0)
    return e;
  const c = new Proxy(
    e,
    i === 2 ? s : n
  );
  return r.set(e, c), c;
}
// @__NO_SIDE_EFFECTS__
function te(e) {
  return /* @__PURE__ */ z(e) ? /* @__PURE__ */ te(e.__v_raw) : !!(e && e.__v_isReactive);
}
// @__NO_SIDE_EFFECTS__
function z(e) {
  return !!(e && e.__v_isReadonly);
}
// @__NO_SIDE_EFFECTS__
function $(e) {
  return !!(e && e.__v_isShallow);
}
// @__NO_SIDE_EFFECTS__
function tt(e) {
  return e ? !!e.__v_raw : !1;
}
// @__NO_SIDE_EFFECTS__
function _(e) {
  const t = e && e.__v_raw;
  return t ? /* @__PURE__ */ _(t) : e;
}
function Bs(e) {
  return !et(e, "__v_skip") && Object.isExtensible(e) && ws(e, "__v_skip", !0), e;
}
const B = (e) => T(e) ? /* @__PURE__ */ Wn(e) : e, _e = (e) => T(e) ? /* @__PURE__ */ Rt(e) : e;
// @__NO_SIDE_EFFECTS__
function A(e) {
  return e ? e.__v_isRef === !0 : !1;
}
// @__NO_SIDE_EFFECTS__
function ce(e) {
  return Js(e, !1);
}
function Js(e, t) {
  return /* @__PURE__ */ A(e) ? e : new Ys(e, t);
}
class Ys {
  constructor(t, n) {
    this.dep = new Lt(), this.__v_isRef = !0, this.__v_isShallow = !1, this._rawValue = n ? t : /* @__PURE__ */ _(t), this._value = n ? t : B(t), this.__v_isShallow = n;
  }
  get value() {
    return process.env.NODE_ENV !== "production" ? this.dep.track({
      target: this,
      type: "get",
      key: "value"
    }) : this.dep.track(), this._value;
  }
  set value(t) {
    const n = this._rawValue, s = this.__v_isShallow || /* @__PURE__ */ $(t) || /* @__PURE__ */ z(t);
    t = s ? t : /* @__PURE__ */ _(t), ee(t, n) && (this._rawValue = t, this._value = s ? t : B(t), process.env.NODE_ENV !== "production" ? this.dep.trigger({
      target: this,
      type: "set",
      key: "value",
      newValue: t,
      oldValue: n
    }) : this.dep.trigger());
  }
}
function kt(e) {
  return /* @__PURE__ */ A(e) ? e.value : e;
}
const qs = {
  get: (e, t, n) => t === "__v_raw" ? e : kt(Reflect.get(e, t, n)),
  set: (e, t, n, s) => {
    const r = e[t];
    return /* @__PURE__ */ A(r) && !/* @__PURE__ */ A(n) ? (r.value = n, !0) : Reflect.set(e, t, n, s);
  }
};
function Gs(e) {
  return /* @__PURE__ */ te(e) ? e : new Proxy(e, qs);
}
class Xs {
  constructor(t, n, s) {
    this.fn = t, this.setter = n, this._value = void 0, this.dep = new Lt(this), this.__v_isRef = !0, this.deps = void 0, this.depsTail = void 0, this.flags = 16, this.globalVersion = Le - 1, this.next = void 0, this.effect = this, this.__v_isReadonly = !n, this.isSSR = s;
  }
  /**
   * @internal
   */
  notify() {
    if (this.flags |= 16, !(this.flags & 8) && // avoid infinite self recursion
    y !== this)
      return Tn(this, !0), !0;
    process.env.NODE_ENV;
  }
  get value() {
    const t = process.env.NODE_ENV !== "production" ? this.dep.track({
      target: this,
      type: "get",
      key: "value"
    }) : this.dep.track();
    return Cn(this), t && (t.version = this.dep.version), this._value;
  }
  set value(t) {
    this.setter ? this.setter(t) : process.env.NODE_ENV !== "production" && Y("Write operation failed: computed value is readonly");
  }
}
// @__NO_SIDE_EFFECTS__
function Qs(e, t, n = !1) {
  let s, r;
  N(e) ? s = e : (s = e.get, r = e.set);
  const o = new Xs(s, r, n);
  return process.env.NODE_ENV, o;
}
const Ye = {}, nt = /* @__PURE__ */ new WeakMap();
let me;
function Zs(e, t = !1, n = me) {
  if (n) {
    let s = nt.get(n);
    s || nt.set(n, s = []), s.push(e);
  } else process.env.NODE_ENV !== "production" && !t && Y(
    "onWatcherCleanup() was called when there was no active watcher to associate with."
  );
}
function er(e, t, n = Re) {
  const { immediate: s, deep: r, once: o, scheduler: i, augmentJob: c, call: l, onStop: u } = n, f = (m) => {
    (n.onWarn || Y)(
      "Invalid watch source: ",
      m,
      "A watch source can only be a getter/effect function, a ref, a reactive object, or an array of these types."
    );
  }, a = (m) => r ? m : /* @__PURE__ */ $(m) || r === !1 || r === 0 ? Z(m, 1) : Z(m);
  let p, g, d, h, k = !1, R = !1;
  if (/* @__PURE__ */ A(e) ? (g = () => e.value, k = /* @__PURE__ */ $(e)) : /* @__PURE__ */ te(e) ? (g = () => a(e), k = !0) : b(e) ? (R = !0, k = e.some((m) => /* @__PURE__ */ te(m) || /* @__PURE__ */ $(m)), g = () => e.map((m) => {
    if (/* @__PURE__ */ A(m))
      return m.value;
    if (/* @__PURE__ */ te(m))
      return a(m);
    if (N(m))
      return l ? l(m, 2) : m();
    process.env.NODE_ENV !== "production" && f(m);
  })) : N(e) ? t ? g = l ? () => l(e, 2) : e : g = () => {
    if (d) {
      Ne();
      try {
        d();
      } finally {
        Se();
      }
    }
    const m = me;
    me = p;
    try {
      return l ? l(e, 3, [h]) : e(h);
    } finally {
      me = m;
    }
  } : (g = ye, process.env.NODE_ENV !== "production" && f(e)), t && r) {
    const m = g, j = r === !0 ? 1 / 0 : r;
    g = () => Z(m(), R ? j + 1 : j);
  }
  const M = On(), O = () => {
    p.stop(), M && M.active && gs(M.effects, p);
  };
  let q = !1;
  if (o && t) {
    const m = t;
    t = (...j) => {
      q = !0;
      try {
        return m(...j);
      } finally {
        O();
      }
    };
  }
  let w = R ? new Array(e.length).fill(Ye) : Ye;
  const ne = (m) => {
    if (!(q || !(p.flags & 1) || !p.dirty && !m))
      if (t) {
        const j = p.run();
        if (m || r || k || (R ? j.some(($e, se) => ee($e, w[se])) : ee(j, w))) {
          const $e = me;
          Ne();
          try {
            d && d(), me = p;
            const se = [
              j,
              // pass undefined as the old value when it's changed for the first time
              w === Ye ? void 0 : R && w[0] === Ye ? [] : w,
              h
            ];
            w = j, l ? l(t, 3, se) : (
              // @ts-expect-error
              t(...se)
            );
          } finally {
            me = $e, Se();
          }
        }
      } else
        p.run();
  };
  return c && c(ne), p = new Vs(g), p.scheduler = i ? () => i(ne, !1) : ne, h = (m) => Zs(m, !1, p), d = p.onStop = () => {
    const m = nt.get(p);
    if (m) {
      if (l)
        l(m, 4);
      else
        for (const j of m) j();
      nt.delete(p);
    }
  }, u && (p.onStop = () => {
    d(), u();
  }), process.env.NODE_ENV !== "production" && (p.onTrack = n.onTrack, p.onTrigger = n.onTrigger), t ? s ? ne(!0) : w = p.run() : i ? i(ne.bind(null, !0), !0) : p.run(), O.pause = p.pause.bind(p), O.resume = p.resume.bind(p), O.stop = O, O;
}
function Z(e, t = 1 / 0, n) {
  if (t <= 0 || !T(e) || e.__v_skip || (n = n || /* @__PURE__ */ new Map(), (n.get(e) || 0) >= t))
    return e;
  if (n.set(e, t), t--, /* @__PURE__ */ A(e))
    Z(e.value, t, n);
  else if (b(e))
    if (/* @__PURE__ */ te(e) && !/* @__PURE__ */ z(e) && !/* @__PURE__ */ $(e)) {
      const s = /* @__PURE__ */ _(e);
      H(s, "iterate", ke);
      for (let r = 0; r < s.length; r++) {
        const o = s[r];
        Z(/* @__PURE__ */ A(o) ? o : B(o), t, n);
      }
    } else
      for (let s = 0; s < e.length; s++)
        Z(e[s], t, n);
  else if (mn(e) || be(e))
    e.forEach((s) => {
      Z(s, t, n);
    });
  else if (bn(e)) {
    for (const r in e)
      Z(e[r], t, n);
    const s = /* @__PURE__ */ _(e);
    for (const r of Object.getOwnPropertySymbols(s))
      Object.prototype.propertyIsEnumerable.call(s, r) && Z(e[r], t, n);
  }
  return e;
}
const we = [];
function tr(e) {
  we.push(e);
}
function nr() {
  we.pop();
}
let wt = !1;
function S(e, ...t) {
  if (wt) return;
  wt = !0, Ne();
  const n = we.length ? we[we.length - 1].component : null, s = n && n.appContext.config.warnHandler, r = sr();
  if (s)
    gt(
      s,
      n,
      11,
      [
        // eslint-disable-next-line no-restricted-syntax
        e + t.map((o) => {
          var i, c;
          return (c = (i = o.toString) == null ? void 0 : i.call(o)) != null ? c : JSON.stringify(o);
        }).join(""),
        n && n.proxy,
        r.map(
          ({ vnode: o }) => `at <${ls(n, o.type)}>`
        ).join(`
`),
        r
      ]
    );
  else {
    const o = [`[Vue warn]: ${e}`, ...t];
    r.length && o.push(`
`, ...rr(r)), console.warn(...o);
  }
  Se(), wt = !1;
}
function sr() {
  let e = we[we.length - 1];
  if (!e)
    return [];
  const t = [];
  for (; e; ) {
    const n = t[0];
    n && n.vnode === e ? n.recurseCount++ : t.push({
      vnode: e,
      recurseCount: 0
    });
    const s = e.component && e.component.parent;
    e = s && s.vnode;
  }
  return t;
}
function rr(e) {
  const t = [];
  return e.forEach((n, s) => {
    t.push(...s === 0 ? [] : [`
`], ...or(n));
  }), t;
}
function or({ vnode: e, recurseCount: t }) {
  const n = t > 0 ? `... (${t} recursive calls)` : "", s = e.component ? e.component.parent == null : !1, r = ` at <${ls(
    e.component,
    e.type,
    s
  )}`, o = ">" + n;
  return e.props ? [r, ...ir(e.props), o] : [r + o];
}
function ir(e) {
  const t = [], n = Object.keys(e);
  return n.slice(0, 3).forEach((s) => {
    t.push(...Kn(s, e[s]));
  }), n.length > 3 && t.push(" ..."), t;
}
function Kn(e, t, n) {
  return U(t) ? (t = JSON.stringify(t), n ? t : [`${e}=${t}`]) : typeof t == "number" || typeof t == "boolean" || t == null ? n ? t : [`${e}=${t}`] : /* @__PURE__ */ A(t) ? (t = Kn(e, /* @__PURE__ */ _(t.value), !0), n ? t : [`${e}=Ref<`, t, ">"]) : N(t) ? [`${e}=fn${t.name ? `<${t.name}>` : ""}`] : (t = /* @__PURE__ */ _(t), n ? t : [`${e}=`, t]);
}
const Ut = {
  sp: "serverPrefetch hook",
  bc: "beforeCreate hook",
  c: "created hook",
  bm: "beforeMount hook",
  m: "mounted hook",
  bu: "beforeUpdate hook",
  u: "updated",
  bum: "beforeUnmount hook",
  um: "unmounted hook",
  a: "activated hook",
  da: "deactivated hook",
  ec: "errorCaptured hook",
  rtc: "renderTracked hook",
  rtg: "renderTriggered hook",
  0: "setup function",
  1: "render function",
  2: "watcher getter",
  3: "watcher callback",
  4: "watcher cleanup function",
  5: "native event handler",
  6: "component event handler",
  7: "vnode hook",
  8: "directive hook",
  9: "transition hook",
  10: "app errorHandler",
  11: "app warnHandler",
  12: "ref function",
  13: "async component loader",
  14: "scheduler flush",
  15: "component update",
  16: "app unmount cleanup function"
};
function gt(e, t, n, s) {
  try {
    return s ? e(...s) : e();
  } catch (r) {
    mt(r, t, n);
  }
}
function zt(e, t, n, s) {
  if (N(e)) {
    const r = gt(e, t, n, s);
    return r && vs(r) && r.catch((o) => {
      mt(o, t, n, void 0, !0);
    }), r;
  }
  if (b(e)) {
    const r = [];
    for (let o = 0; o < e.length; o++)
      r.push(zt(e[o], t, n, s));
    return r;
  } else process.env.NODE_ENV !== "production" && S(
    `Invalid value type passed to callWithAsyncErrorHandling(): ${typeof e}`
  );
}
function mt(e, t, n, s = !0, r = !1) {
  const o = t ? t.vnode : null, { errorHandler: i, throwUnhandledErrorInProduction: c } = t && t.appContext.config || Re;
  if (t) {
    let l = t.parent;
    const u = t.proxy, f = process.env.NODE_ENV !== "production" ? Ut[n] : `https://vuejs.org/error-reference/#runtime-${n}`;
    for (; l; ) {
      const a = l.ec;
      if (a && !l.isUnmounted && // Async failures may outlive stopped scopes whose unmount effects
      // are deferred or discarded by Suspense.
      (!r || l.scope.active)) {
        for (let p = 0; p < a.length; p++)
          if (a[p](e, u, f) === !1)
            return;
      }
      l = l.parent;
    }
    if (i) {
      Ne(), gt(i, null, 10, [
        e,
        u,
        f
      ]), Se();
      return;
    }
  }
  cr(e, n, o, s, c);
}
function cr(e, t, n, s = !0, r = !1) {
  if (process.env.NODE_ENV !== "production") {
    const o = Ut[t];
    if (n && tr(n), S(`Unhandled error${o ? ` during execution of ${o}` : ""}`), n && nr(), s)
      throw e;
    console.error(e);
  } else {
    if (r)
      throw e;
    console.error(e);
  }
}
const J = [];
let oe = -1;
const Te = [];
let fe = null, Ve = 0;
const Un = /* @__PURE__ */ Promise.resolve();
let st = null;
const lr = 100;
function ar(e) {
  const t = st || Un;
  return e ? t.then(this ? e.bind(this) : e) : t;
}
function ur(e) {
  let t = oe + 1, n = J.length;
  for (; t < n; ) {
    const s = t + n >>> 1, r = J[s], o = We(r);
    o < e || o === e && r.flags & 2 ? t = s + 1 : n = s;
  }
  return t;
}
function rt(e) {
  if (!(e.flags & 1)) {
    const t = We(e), n = J[J.length - 1];
    !n || // fast path when the job id is larger than the tail
    !(e.flags & 2) && t >= We(n) ? J.push(e) : J.splice(ur(t), 0, e), e.flags |= 1, zn();
  }
}
function zn() {
  st || (st = Un.then(Bn));
}
function Ct(e) {
  if (!b(e))
    fe && e.id === -1 ? fe.splice(Ve + 1, 0, e) : e.flags & 1 || (Te.push(e), e.flags |= 1);
  else
    for (let t = 0; t < e.length; t++)
      Te.push(e[t]);
  zn();
}
function fr(e, t, n = 0) {
  if (Te.length) {
    let s = Te, r = 0;
    const o = [...new Set(s)].sort((i, c) => We(i) - We(c));
    if (Te.length = r, fe) {
      for (let i = 0; i < o.length; i++)
        fe.push(o[i]);
      return;
    }
    for (fe = o, process.env.NODE_ENV !== "production" && (e = e || /* @__PURE__ */ new Map()), Ve = 0; Ve < fe.length; Ve++) {
      const i = fe[Ve];
      process.env.NODE_ENV !== "production" && Jn(e, i) || (i.flags & 4 && (i.flags &= -2), i.flags & 8 || i(), i.flags &= -2);
    }
    fe = null, Ve = 0;
  }
}
const We = (e) => e.id == null ? e.flags & 2 ? -1 : 1 / 0 : e.id;
function Bn(e) {
  process.env.NODE_ENV !== "production" && (e = e || /* @__PURE__ */ new Map());
  const t = process.env.NODE_ENV !== "production" ? (n) => Jn(e, n) : ye;
  try {
    for (oe = 0; oe < J.length; oe++) {
      const n = J[oe];
      if (n && !(n.flags & 8)) {
        if (process.env.NODE_ENV !== "production" && t(n))
          continue;
        n.flags & 4 && (n.flags &= -2), gt(
          n,
          n.i,
          n.i ? 15 : 14
        ), n.flags & 4 || (n.flags &= -2);
      }
    }
  } finally {
    for (; oe < J.length; oe++) {
      const n = J[oe];
      n && (n.flags &= -2);
    }
    oe = -1, J.length = 0, fr(e), st = null, (J.length || Te.length) && Bn(e);
  }
}
function Jn(e, t) {
  const n = e.get(t) || 0;
  if (n > lr) {
    const s = t.i, r = s && Gt(s.type);
    return mt(
      `Maximum recursive updates exceeded${r ? ` in component <${r}>` : ""}. This means you have a reactive effect that is mutating its own dependencies and thus recursively triggering itself. Possible sources include component template, render function, updated hook or watcher source function.`,
      null,
      10
    ), !0;
  }
  return e.set(t, n + 1), !1;
}
const De = /* @__PURE__ */ new Map();
process.env.NODE_ENV !== "production" && (dt().__VUE_HMR_RUNTIME__ = {
  createRecord: Nt(pr),
  rerender: Nt(dr),
  reload: Nt(hr)
});
const ot = /* @__PURE__ */ new Map();
function pr(e, t) {
  return ot.has(e) ? !1 : (ot.set(e, {
    initialDef: it(t),
    instances: /* @__PURE__ */ new Set()
  }), !0);
}
function it(e) {
  return as(e) ? e.__vccOpts : e;
}
function dr(e, t) {
  const n = ot.get(e);
  n && (n.initialDef.render = t, [...n.instances].forEach((s) => {
    t && (s.render = t, it(s.type).render = t), s.renderCache = [], s.job.flags & 8 || s.update();
  }));
}
function hr(e, t) {
  const n = ot.get(e);
  if (!n) return;
  t = it(t), nn(n.initialDef, t);
  const s = [...n.instances];
  for (let r = 0; r < s.length; r++) {
    const o = s[r], i = it(o.type);
    let c = De.get(i);
    if (c || (i !== n.initialDef && nn(i, t), De.set(i, c = /* @__PURE__ */ new Set())), c.add(o), o.appContext.propsCache.delete(o.type), o.appContext.emitsCache.delete(o.type), o.appContext.optionsCache.delete(o.type), o.ceReload)
      c.add(o), o.ceReload(t.styles), c.delete(o);
    else if (o.parent) {
      const l = () => {
        if (!o.scope.active) return;
        const u = o.asyncDep && !o.asyncResolved ? o : es(o.parent);
        if (u) {
          u.asyncDep.catch(ye).then(() => {
            o.scope.active && (u.asyncResolved || !u.scope.active) && rt(l);
          });
          return;
        }
        c = De.get(i), c || De.set(i, c = /* @__PURE__ */ new Set()), c.add(o);
        try {
          o.parent.update();
        } finally {
          c.delete(o), Ct(() => De.clear());
        }
      };
      rt(l);
    } else o.appContext.reload ? o.appContext.reload() : typeof window < "u" ? window.location.reload() : console.warn(
      "[HMR] Root or manually mounted instance modified. Full reload required."
    );
    o.root.ce && o !== o.root && o.root.ce._removeChildStyle(i);
  }
  Ct(() => {
    De.clear();
  });
}
function nn(e, t) {
  P(e, t);
  for (const n in e)
    n !== "__file" && !(n in t) && delete e[n];
}
function Nt(e) {
  return (t, n) => {
    try {
      return e(t, n);
    } catch (s) {
      console.error(s), console.warn(
        "[HMR] Something went wrong during Vue component hot-reload. Full reload required."
      );
    }
  };
}
let de, Me = [], It = !1;
function _r(e, ...t) {
  de ? de.emit(e, ...t) : It || Me.push({ event: e, args: t });
}
function Yn(e, t) {
  var n, s;
  de = e, de ? (de.enabled = !0, Me.forEach(({ event: r, args: o }) => de.emit(r, ...o)), Me = []) : /* handle late devtools injection - only do this if we are in an actual */ /* browser environment to avoid the timer handle stalling test runner exit */ /* (#4815) */ typeof window < "u" && // some envs mock window but not fully
  window.HTMLElement && // also exclude jsdom
  // eslint-disable-next-line no-restricted-syntax
  !((s = (n = window.navigator) == null ? void 0 : n.userAgent) != null && s.includes("jsdom")) ? ((t.__VUE_DEVTOOLS_HOOK_REPLAY__ = t.__VUE_DEVTOOLS_HOOK_REPLAY__ || []).push((o) => {
    Yn(o, t);
  }), setTimeout(() => {
    de || (t.__VUE_DEVTOOLS_HOOK_REPLAY__ = null, It = !0, Me = []);
  }, 3e3)) : (It = !0, Me = []);
}
const gr = /* @__PURE__ */ mr(
  "component:updated"
  /* COMPONENT_UPDATED */
);
// @__NO_SIDE_EFFECTS__
function mr(e) {
  return (t) => {
    _r(
      e,
      t.appContext.app,
      t.uid,
      t.parent ? t.parent.uid : void 0,
      t
    );
  };
}
let I = null, qn = null;
function sn(e) {
  const t = I;
  return I = e, qn = e && e.type.__scopeId || null, t;
}
function vr(e, t = I, n) {
  if (!t || e._n)
    return e;
  const s = (...r) => {
    s._d && lt(-1);
    const o = sn(t), i = he.length;
    let c;
    try {
      c = e(...r);
    } finally {
      for (let l = he.length; l > i; l--) qt();
      sn(o), s._d && lt(1);
    }
    return process.env.NODE_ENV !== "production" && gr(t), c;
  };
  return s._n = !0, s._c = !0, s._d = !0, s;
}
function rn(e, t) {
  if (I === null)
    return process.env.NODE_ENV !== "production" && S("withDirectives can only be used inside render functions."), e;
  const n = cs(I), s = e.dirs || (e.dirs = []);
  for (let r = 0; r < t.length; r++) {
    let [o, i, c, l = Re] = t[r];
    o && (N(o) && (o = {
      mounted: o,
      updated: o
    }), o.deep && Z(i), s.push({
      dir: o,
      instance: n,
      value: i,
      oldValue: void 0,
      arg: c,
      modifiers: l
    }));
  }
  return e;
}
function yr(e, t, n = !1) {
  const s = os();
  if (s || Wr) {
    let r = s ? s.parent == null || s.ce ? s.vnode.appContext && s.vnode.appContext.provides : s.parent.provides : void 0;
    if (r && e in r)
      return r[e];
    if (arguments.length > 1)
      return n && N(t) ? t.call(s && s.proxy) : t;
    process.env.NODE_ENV !== "production" && S(`injection "${String(e)}" not found.`);
  } else process.env.NODE_ENV !== "production" && S("inject() can only be used inside setup() or functional components.");
}
const br = /* @__PURE__ */ Symbol.for("v-scx"), Er = () => {
  {
    const e = yr(br);
    return e || process.env.NODE_ENV !== "production" && S(
      "Server rendering context not provided. Make sure to only call useSSRContext() conditionally in the server build."
    ), e;
  }
};
function wr(e, t, n) {
  return process.env.NODE_ENV !== "production" && !N(t) && S(
    "`watch(fn, options?)` signature has been moved to a separate API. Use `watchEffect(fn, options?)` instead. `watch` now only supports `watch(source, cb, options?) signature."
  ), Gn(e, t, n);
}
function Gn(e, t, n = Re) {
  const { immediate: s, deep: r, flush: o, once: i } = n;
  process.env.NODE_ENV !== "production" && !t && (s !== void 0 && S(
    'watch() "immediate" option is only respected when using the watch(source, callback, options?) signature.'
  ), r !== void 0 && S(
    'watch() "deep" option is only respected when using the watch(source, callback, options?) signature.'
  ), i !== void 0 && S(
    'watch() "once" option is only respected when using the watch(source, callback, options?) signature.'
  ));
  const c = P({}, n);
  process.env.NODE_ENV !== "production" && (c.onWarn = S);
  const l = t && s || !t && o !== "post";
  let u;
  if (Ie) {
    if (o === "sync") {
      const d = Er();
      u = d.__watcherHandles || (d.__watcherHandles = []);
    } else if (!l) {
      const d = () => {
      };
      return d.stop = ye, d.resume = ye, d.pause = ye, d;
    }
  }
  let f = xe, a;
  if (f && On() !== f.scope)
    if (f.scope.active) {
      const d = f.scope.run(() => new Ds());
      d.run(
        () => Dn(
          () => (
            // deferred: the watchers this unmount stops still report to the owner
            Promise.resolve().then(() => {
              f = null, a && (a.i = null);
            })
          )
        )
      ), c.onStop = () => d.stop();
    } else
      f = null;
  c.call = (d, h, k) => zt(d, f, h, k);
  let p = !1;
  o === "post" ? c.scheduler = (d) => {
    d.i = f, Ur(d, f && f.suspense);
  } : o !== "sync" && (p = !0, c.scheduler = (d, h) => {
    h ? d() : rt(d);
  }), c.augmentJob = (d) => {
    a = d, t && (d.flags |= 4), p && (d.flags |= 2, f && (d.id = f.uid, d.i = f));
  };
  const g = er(e, t, c);
  return Ie && (u ? u.push(g) : l && g()), g;
}
function Nr(e, t, n) {
  const s = this.proxy, r = U(e) ? e.includes(".") ? Sr(s, e) : () => s[e] : e.bind(s, s);
  let o;
  N(t) ? o = t : (o = t.handler, n = t);
  const i = is(this), c = Gn(r, o.bind(s), n);
  return i(), c;
}
function Sr(e, t) {
  const n = t.split(".");
  return () => {
    let s = e;
    for (let r = 0; r < n.length && s; r++)
      s = s[n[r]];
    return s;
  };
}
const Bt = (e) => e.__isTeleport;
function xr(e) {
  let t = e[0];
  if (e.length > 1) {
    let n = !1;
    for (const s of e)
      if (s.type !== Ce) {
        if (process.env.NODE_ENV !== "production" && n) {
          S(
            "<transition> can only be used on a single element or component. Use <transition-group> for lists."
          );
          break;
        }
        if (t = s, n = !0, process.env.NODE_ENV === "production") break;
      }
  }
  return t;
}
function Or(e) {
  if (!Xn(e))
    return Bt(e.type) && e.children ? xr(e.children) : e;
  if (e.component)
    return e.component.subTree;
  const { shapeFlag: t, children: n } = e;
  if (n) {
    if (t & 16)
      return n[0];
    if (t & 32 && N(n.default))
      return n.default();
  }
}
function Qe(e, t) {
  if (e.shapeFlag & 6 && e.component) {
    e.transition = t;
    const n = e.component.subTree;
    Qe(
      Bt(n.type) && Or(n) || n,
      t
    );
  } else if (e.shapeFlag & 128) {
    const n = e.suspense;
    if (n) {
      const s = n.isHydrating ? n.pendingBranch : n.activeBranch;
      s && Qe(s, t.clone(s));
    } else
      e.ssContent.transition = t.clone(e.ssContent), e.ssFallback.transition = t.clone(e.ssFallback);
  } else if (e.transition = t, e.type === le && b(e.children)) {
    const n = Yt(e.children, !1);
    n && Qe(n, t);
  }
}
// @__NO_SIDE_EFFECTS__
function Jt(e, t) {
  return N(e) ? (
    // #8236: extend call and options.name access are considered side-effects
    // by Rollup, so we have to wrap it in a pure-annotated IIFE.
    P({ name: e.name }, t, { setup: e })
  ) : e;
}
function Dr(e) {
  e.ids = [e.ids[0] + e.ids[2]++ + "-", 0, 0];
}
const on = (e) => e.nodeType === 8;
dt().requestIdleCallback;
dt().cancelIdleCallback;
function Vr(e, t) {
  if (on(e) && e.data === "[") {
    let n = 1, s = e.nextSibling;
    for (; s; ) {
      if (s.nodeType === 1) {
        if (t(s) === !1)
          break;
      } else if (on(s))
        if (s.data === "]") {
          if (--n === 0) break;
        } else s.data === "[" && n++;
      s = s.nextSibling;
    }
  } else
    t(e);
}
const Tr = (e) => !!e.type.__asyncLoader;
// @__NO_SIDE_EFFECTS__
function cn(e) {
  N(e) && (e = { loader: e });
  const {
    loader: t,
    loadingComponent: n,
    errorComponent: s,
    delay: r = 200,
    hydrate: o,
    timeout: i,
    // undefined = never times out
    suspensible: c = !0,
    onError: l
  } = e;
  let u = null, f, a = 0;
  const p = () => (a++, u = null, g()), g = () => {
    let d;
    return u || (d = u = t().catch((h) => {
      if (h = h instanceof Error ? h : new Error(String(h)), l)
        return new Promise((k, R) => {
          l(h, () => k(p()), () => R(h), a + 1);
        });
      throw h;
    }).then((h) => {
      if (d !== u && u)
        return u;
      if (process.env.NODE_ENV !== "production" && !h && S(
        "Async component loader resolved to undefined. If you are using retry(), make sure to return its return value."
      ), h && (h.__esModule || h[Symbol.toStringTag] === "Module") && (h = h.default), process.env.NODE_ENV !== "production" && h && !T(h) && !N(h))
        throw new Error(`Invalid async component load result: ${h}`);
      return f = h, h;
    }));
  };
  return /* @__PURE__ */ Jt({
    name: "AsyncComponentWrapper",
    __asyncLoader: g,
    __asyncHydrate(d, h, k) {
      const R = d.isConnected;
      let M = !1;
      (h.bu || (h.bu = [])).push(() => M = !0);
      const O = () => {
        if (M) {
          process.env.NODE_ENV !== "production" && S(
            `Skipping lazy hydration for component '${Gt(f) || f.__file}': it was updated before lazy hydration performed.`
          );
          return;
        }
        !d.parentNode || R && !d.isConnected || k();
      }, q = o ? () => {
        const w = o(
          O,
          (ne) => Vr(d, ne)
        );
        w && (h.bum || (h.bum = [])).push(w);
      } : O;
      f ? q() : g().then(() => !h.isUnmounted && q());
    },
    get __asyncResolved() {
      return f;
    },
    setup() {
      const d = xe;
      if (Dr(d), f)
        return () => qe(f, d);
      const h = (w) => {
        u = null, mt(
          w,
          d,
          13,
          !s,
          !0
        );
      };
      if (c && d.suspense || Ie)
        return g().then((w) => () => qe(w, d)).catch((w) => (h(w), () => s ? G(s, {
          error: w
        }) : null));
      const k = /* @__PURE__ */ ce(!1), R = /* @__PURE__ */ ce(), M = /* @__PURE__ */ ce(!!r);
      let O, q;
      return Dn(() => {
        O != null && clearTimeout(O), q != null && clearTimeout(q);
      }), r && (q = setTimeout(() => {
        d.isUnmounted || (M.value = !1);
      }, r)), i != null && (O = setTimeout(() => {
        if (!d.isUnmounted && !k.value && !R.value) {
          const w = new Error(
            `Async component timed out after ${i}ms.`
          );
          h(w), R.value = w;
        }
      }, i)), g().then(() => {
        d.isUnmounted || (k.value = !0, d.parent && Xn(d.parent.vnode) && d.parent.update());
      }).catch((w) => {
        if (d.isUnmounted) {
          u = null;
          return;
        }
        h(w), R.value = w;
      }), () => {
        if (k.value && f)
          return qe(f, d);
        if (R.value && s)
          return G(s, {
            error: R.value
          });
        if (n && !M.value)
          return qe(
            n,
            d
          );
      };
    }
  });
}
function qe(e, t) {
  const { ref: n, props: s, children: r, ce: o } = t.vnode, i = G(e, s, r);
  return i.ref = n, i.ce = o, delete t.vnode.ce, i;
}
const Xn = (e) => e.type.__isKeepAlive;
function Rr(e, t, n = xe, s = !1) {
  if (n) {
    const r = n[e] || (n[e] = []), o = t.__weh || (t.__weh = (...i) => {
      Ne();
      const c = is(n), l = zt(t, n, e, i);
      return c(), Se(), l;
    });
    return s ? r.unshift(o) : r.push(o), o;
  } else if (process.env.NODE_ENV !== "production") {
    const r = bs(Ut[e].replace(/ hook$/, ""));
    S(
      `${r} is called when there is no active component instance to be associated with. Lifecycle injection APIs can only be used during execution of setup(). If you are using async setup(), make sure to register lifecycle hooks before the first await statement.`
    );
  }
}
const kr = (e) => (t, n = xe) => {
  (!Ie || e === "sp") && Rr(e, (...s) => t(...s), n);
}, Cr = kr("m"), Ir = /* @__PURE__ */ Symbol.for("v-ndc");
function ln(e, t, n, s) {
  let r;
  const o = n, i = b(e);
  if (i || U(e)) {
    const c = i && /* @__PURE__ */ te(e);
    let l = !1, u = !1;
    c && (l = !/* @__PURE__ */ $(e), u = /* @__PURE__ */ z(e), e = _t(e)), r = new Array(e.length);
    for (let f = 0, a = e.length; f < a; f++)
      r[f] = t(
        l ? u ? _e(B(e[f])) : B(e[f]) : e[f],
        f,
        void 0,
        o
      );
  } else if (typeof e == "number")
    if (!Number.isInteger(e) || e < 0)
      process.env.NODE_ENV !== "production" && S(
        `The v-for range expects a positive integer value but got ${e}.`
      ), r = [];
    else {
      r = new Array(e);
      for (let c = 0; c < e; c++)
        r[c] = t(c + 1, c, void 0, o);
    }
  else if (T(e))
    if (e[Symbol.iterator])
      r = Array.from(
        e,
        (c, l) => t(c, l, void 0, o)
      );
    else {
      const c = Object.keys(e);
      r = new Array(c.length);
      for (let l = 0, u = c.length; l < u; l++) {
        const f = c[l];
        r[l] = t(e[f], f, l, o);
      }
    }
  else
    r = [];
  return r;
}
function $r(e, t, n, s, r, o) {
  if (n == null && (n = {}), I.ce || I.parent && Tr(I.parent) && I.parent.ce) {
    const u = n, f = Object.keys(u).length > 0;
    return D(), at(
      le,
      null,
      [G("slot", u, s)],
      f ? -2 : 64
    );
  }
  let i = e[t];
  process.env.NODE_ENV !== "production" && i && i.length > 1 && (S(
    "SSR-optimized slot function detected in a non-SSR-optimized render function. You need to mark this component with $dynamic-slots in the parent template."
  ), i = () => []), i && i._c && (i._d = !1);
  const c = he.length;
  D();
  let l;
  try {
    const u = i && Qn(i(n)), f = n.key || o || // slot content array of a dynamic conditional slot may have a branch
    // key attached in the `createSlots` helper, respect that
    u && u.key;
    l = at(
      le,
      {
        key: (f && !ge(f) ? f : `_${t}`) + // #7256 force differentiate fallback content from actual content
        (!u && s ? "_fb" : "")
      },
      u || (s ? s() : []),
      u && e._ === 1 ? 64 : -2
    );
  } catch (u) {
    for (let f = he.length; f > c; f--) qt();
    throw u;
  } finally {
    i && i._c && (i._d = !0);
  }
  return l.scopeId && (l.slotScopeIds = [l.scopeId + "-s"]), l;
}
function Qn(e) {
  return e.some((t) => Ue(t) ? !(t.type === Ce || t.type === le && !Qn(t.children)) : !0) ? e : null;
}
const $t = (e) => e ? Zr(e) ? cs(e) : $t(e.parent) : null, Ar = (e) => {
  let t = !1;
  for (; ; ) {
    if (e.patchFlag > 0 && e.patchFlag & 2048) {
      const r = Yt(e.children);
      if (!r)
        return;
      e = r, t = !0;
      continue;
    }
    const n = e.component;
    if (n && n.subTree) {
      e = n.subTree;
      continue;
    }
    const s = e.suspense;
    if (s && s.activeBranch) {
      e = s.activeBranch;
      continue;
    }
    return t ? e.el : void 0;
  }
}, Pr = (e) => {
  const t = e.subTree && Ar(e.subTree);
  return t === void 0 ? e.vnode.el : t;
}, St = (
  // Move PURE marker to new line to workaround compiler discarding it
  // due to type annotation
  /* @__PURE__ */ P(/* @__PURE__ */ Object.create(null), {
    $: (e) => e,
    $el: (e) => process.env.NODE_ENV !== "production" ? Pr(e) : e.vnode.el,
    $data: (e) => e.data,
    $props: (e) => process.env.NODE_ENV !== "production" ? /* @__PURE__ */ Je(e.props) : e.props,
    $attrs: (e) => process.env.NODE_ENV !== "production" ? /* @__PURE__ */ Je(e.attrs) : e.attrs,
    $slots: (e) => process.env.NODE_ENV !== "production" ? /* @__PURE__ */ Je(e.slots) : e.slots,
    $refs: (e) => process.env.NODE_ENV !== "production" ? /* @__PURE__ */ Je(e.refs) : e.refs,
    $parent: (e) => $t(e.parent),
    $root: (e) => $t(e.root),
    $host: (e) => e.ce,
    $emit: (e) => e.emit,
    $options: (e) => Fr(e),
    $forceUpdate: (e) => e.f || (e.f = () => {
      rt(e.update);
    }),
    $nextTick: (e) => e.n || (e.n = ar.bind(e.proxy)),
    $watch: (e) => Nr.bind(e)
  })
), Mr = {};
process.env.NODE_ENV !== "production" && (Mr.ownKeys = (e) => (S(
  "Avoid app logic that relies on enumerating keys on a component instance. The keys will be empty in production mode to avoid performance overhead."
), Reflect.ownKeys(e)));
function an(e) {
  return b(e) ? e.reduce(
    (t, n) => (t[n] = null, t),
    {}
  ) : e;
}
function Fr(e) {
  const t = e.type, { mixins: n, extends: s } = t, {
    mixins: r,
    optionsCache: o,
    config: { optionMergeStrategies: i }
  } = e.appContext, c = o.get(t);
  let l;
  return c ? l = c : !r.length && !n && !s ? l = t : (l = {}, r.length && r.forEach(
    (u) => ct(l, u, i, !0)
  ), ct(l, t, i)), T(t) && o.set(t, l), l;
}
function ct(e, t, n, s = !1) {
  const { mixins: r, extends: o } = t;
  o && ct(e, o, n, !0), r && r.forEach(
    (i) => ct(e, i, n, !0)
  );
  for (const i in t)
    if (s && i === "expose")
      process.env.NODE_ENV !== "production" && S(
        '"expose" option is ignored when declared in mixins or extends. It should only be declared in the base component itself.'
      );
    else {
      const c = Hr[i] || n && n[i];
      e[i] = c ? c(e[i], t[i]) : t[i];
    }
  return e;
}
const Hr = {
  data: un,
  props: pn,
  emits: pn,
  // objects
  methods: Fe,
  computed: Fe,
  // lifecycle
  beforeCreate: F,
  created: F,
  beforeMount: F,
  mounted: F,
  beforeUpdate: F,
  updated: F,
  beforeDestroy: F,
  beforeUnmount: F,
  destroyed: F,
  unmounted: F,
  activated: F,
  deactivated: F,
  errorCaptured: F,
  serverPrefetch: F,
  // assets
  components: Fe,
  directives: Fe,
  // watch
  watch: Lr,
  // provide / inject
  provide: un,
  inject: jr
};
function un(e, t) {
  return t ? e ? function() {
    return P(
      N(e) ? e.call(this, this) : e,
      N(t) ? t.call(this, this) : t
    );
  } : t : e;
}
function jr(e, t) {
  return Fe(fn(e), fn(t));
}
function fn(e) {
  if (b(e)) {
    const t = {};
    for (let n = 0; n < e.length; n++)
      t[e[n]] = e[n];
    return t;
  }
  return e;
}
function F(e, t) {
  return e ? [...new Set([].concat(e, t))] : t;
}
function Fe(e, t) {
  return e ? P(/* @__PURE__ */ Object.create(null), e, t) : t;
}
function pn(e, t) {
  return e ? b(e) && b(t) ? [.../* @__PURE__ */ new Set([...e, ...t])] : P(
    /* @__PURE__ */ Object.create(null),
    an(e),
    an(t ?? {})
  ) : t;
}
function Lr(e, t) {
  if (!e) return t;
  if (!t) return e;
  const n = P(/* @__PURE__ */ Object.create(null), e);
  for (const s in t)
    n[s] = F(e[s], t[s]);
  return n;
}
let Wr = null;
function Yt(e, t = !0) {
  let n;
  for (let s = 0; s < e.length; s++) {
    const r = e[s];
    if (Ue(r)) {
      if (r.type !== Ce || r.children === "v-if") {
        if (n)
          return;
        if (n = r, process.env.NODE_ENV !== "production" && t && n.patchFlag > 0 && n.patchFlag & 2048)
          return Yt(n.children);
      }
    } else
      return;
  }
  return n;
}
const Kr = {}, Zn = (e) => Object.getPrototypeOf(e) === Kr, Ur = Br;
function es(e) {
  const t = e.subTree.component;
  if (t)
    return t.asyncDep && !t.asyncResolved ? t : es(t);
}
const zr = (e) => e.__isSuspense;
function Br(e, t) {
  t && t.pendingBranch ? b(e) ? t.effects.push(...e) : t.effects.push(e) : Ct(e);
}
const le = /* @__PURE__ */ Symbol.for("v-fgt"), Jr = /* @__PURE__ */ Symbol.for("v-txt"), Ce = /* @__PURE__ */ Symbol.for("v-cmt"), he = [];
let K = null;
function D(e = !1) {
  he.push(K = e ? null : []);
}
function qt() {
  he.pop(), K = he[he.length - 1] || null;
}
let Ke = 1;
function lt(e, t = !1) {
  Ke += e, e < 0 && K && t && (K.hasOnce = !0);
}
function ts(e) {
  return e.dynamicChildren = Ke > 0 ? K || ds : null, qt(), Ke > 0 && K && K.push(e), e;
}
function C(e, t, n, s, r, o) {
  return ts(
    v(
      e,
      t,
      n,
      s,
      r,
      o,
      !0
    )
  );
}
function at(e, t, n, s, r) {
  return ts(
    G(
      e,
      t,
      n,
      s,
      r,
      !0
    )
  );
}
function Ue(e) {
  return e ? e.__v_isVNode === !0 : !1;
}
const Yr = (...e) => ss(
  ...e
), ns = ({ key: e }) => e ?? null, Ze = ({
  ref: e,
  ref_key: t,
  ref_for: n
}) => (typeof e == "number" && (e = "" + e), e != null ? U(e) || /* @__PURE__ */ A(e) || N(e) ? { i: I, r: e, k: t, f: !!n } : e : null);
function v(e, t = null, n = null, s = 0, r = null, o = e === le ? 0 : 1, i = !1, c = !1) {
  const l = {
    __v_isVNode: !0,
    __v_skip: !0,
    type: e,
    props: t,
    key: t && ns(t),
    ref: t && Ze(t),
    scopeId: qn,
    slotScopeIds: null,
    children: n,
    component: null,
    suspense: null,
    ssContent: null,
    ssFallback: null,
    dirs: null,
    transition: null,
    el: null,
    anchor: null,
    target: null,
    targetStart: null,
    targetAnchor: null,
    staticCount: 0,
    shapeFlag: o,
    patchFlag: s,
    dynamicProps: r,
    dynamicChildren: null,
    appContext: null,
    ctx: I
  };
  if (c ? (ft(l, n), o & 128 && e.normalize(l)) : n && (l.shapeFlag |= U(n) ? 8 : 16), process.env.NODE_ENV !== "production" && l.key !== l.key && S("VNode created with invalid key (NaN). VNode type:", l.type), process.env.NODE_ENV !== "production" && t && l.shapeFlag & 1) {
    const u = t.innerHTML != null ? "innerHTML" : t.textContent != null ? "textContent" : null;
    u && qr(l.children) && S(
      `The \`${u}\` prop on <${l.type}> will override its children. Remove either the \`${u}\` prop or the children.`
    );
  }
  return Ke > 0 && // avoid a block node from tracking itself
  !i && // has current parent block
  K && // presence of a patch flag indicates this node needs patching on updates.
  // component nodes also should always be patched, because even if the
  // component doesn't need to update, it needs to persist the instance on to
  // the next vnode so that it can be properly unmounted later.
  (l.patchFlag > 0 || o & 6) && // the EVENTS flag is only for hydration and if it is the only flag, the
  // vnode should not be considered dynamic due to handler caching.
  l.patchFlag !== 32 && K.push(l), l;
}
function qr(e) {
  return U(e) ? e !== "" : b(e) ? e.length > 0 : !1;
}
const G = process.env.NODE_ENV !== "production" ? Yr : ss;
function ss(e, t = null, n = null, s = 0, r = null, o = !1) {
  if ((!e || e === Ir) && (process.env.NODE_ENV !== "production" && !e && S(`Invalid vnode type when creating vnode: ${e}.`), e = Ce), Ue(e)) {
    const c = ut(
      e,
      t,
      !0
      /* mergeRef: true */
    );
    return n && ft(c, n), Ke > 0 && !o && K && (c.shapeFlag & 6 ? K[K.indexOf(e)] = c : K.push(c)), c.patchFlag = -2, c;
  }
  if (as(e) && (e = e.__vccOpts), t) {
    t = Gr(t);
    let { class: c, style: l } = t;
    c && !U(c) && (t.class = ht(c)), T(l) && (/* @__PURE__ */ tt(l) && !b(l) && (l = P({}, l)), t.style = Mt(l));
  }
  const i = U(e) ? 1 : zr(e) ? 128 : Bt(e) ? 64 : T(e) ? 4 : N(e) ? 2 : 0;
  return process.env.NODE_ENV !== "production" && i & 4 && /* @__PURE__ */ tt(e) && (e = /* @__PURE__ */ _(e), S(
    "Vue received a Component that was made a reactive object. This can lead to unnecessary performance overhead and should be avoided by marking the component with `markRaw` or using `shallowRef` instead of `ref`.",
    `
Component that was made reactive: `,
    e
  )), v(
    e,
    t,
    n,
    s,
    r,
    i,
    o,
    !0
  );
}
function Gr(e) {
  return e ? /* @__PURE__ */ tt(e) ? P({}, e) : Zn(e) ? P({}, e[eo] || e) : e : null;
}
function ut(e, t, n = !1, s = !1) {
  const { props: r, ref: o, patchFlag: i, children: c, transition: l } = e, u = t ? Qr(r || {}, t) : r, f = {
    __v_isVNode: !0,
    __v_skip: !0,
    type: e.type,
    props: u,
    key: u && ns(u),
    ref: t && t.ref ? (
      // #2078 in the case of <component :is="vnode" ref="extra"/>
      // if the vnode itself already has a ref, cloneVNode will need to merge
      // the refs so the single vnode can be set on multiple refs
      n && o ? b(o) ? o.concat(Ze(t)) : [o, Ze(t)] : Ze(t)
    ) : o,
    scopeId: e.scopeId,
    slotScopeIds: e.slotScopeIds,
    children: process.env.NODE_ENV !== "production" && i === -1 && b(c) ? c.map(rs) : c,
    target: e.target,
    targetStart: e.targetStart,
    targetAnchor: e.targetAnchor,
    staticCount: e.staticCount,
    shapeFlag: e.shapeFlag,
    // if the vnode is cloned with extra props, we can no longer assume its
    // existing patch flag to be reliable and need to add the FULL_PROPS flag.
    // note: preserve flag for fragments since they use the flag for children
    // fast paths only.
    patchFlag: t && e.type !== le ? i === -1 ? 16 : i | 16 : i,
    dynamicProps: e.dynamicProps,
    dynamicChildren: e.dynamicChildren,
    appContext: e.appContext,
    dirs: e.dirs,
    transition: l,
    // These should technically only be non-null on mounted VNodes. However,
    // they *should* be copied for kept-alive vnodes. So we just always copy
    // them since them being non-null during a mount doesn't affect the logic as
    // they will simply be overwritten.
    component: e.component,
    suspense: e.suspense,
    ssContent: e.ssContent && ut(e.ssContent),
    ssFallback: e.ssFallback && ut(e.ssFallback),
    placeholder: e.placeholder,
    el: e.el,
    anchor: e.anchor,
    ctx: e.ctx,
    ce: e.ce,
    cacheIndex: e.cacheIndex
  };
  return l && s && Qe(
    f,
    l.clone(f)
  ), f;
}
function rs(e) {
  const t = ut(e);
  return b(e.children) && (t.children = e.children.map(rs)), t;
}
function Xr(e = " ", t = 0) {
  return G(Jr, null, e, t);
}
function ae(e = "", t = !1) {
  return t ? (D(), at(Ce, null, e)) : G(Ce, null, e);
}
function ft(e, t) {
  let n = 0;
  const { shapeFlag: s } = e;
  if (t == null)
    t = null;
  else if (b(t))
    n = 16;
  else if (typeof t == "object")
    if (s & 65) {
      const r = t.default;
      r && (r._c && (r._d = !1), ft(e, r()), r._c && (r._d = !0));
      return;
    } else {
      n = 32;
      const r = t._;
      !r && !Zn(t) ? t._ctx = I : r === 3 && I && (I.slots._ === 1 ? t._ = 1 : (t._ = 2, e.patchFlag |= 1024));
    }
  else if (N(t)) {
    if (s & 65) {
      ft(e, { default: t });
      return;
    }
    t = { default: t, _ctx: I }, n = 32;
  } else
    t = String(t), s & 64 ? (n = 16, t = [Xr(t)]) : n = 8;
  e.children = t, e.shapeFlag |= n;
}
function Qr(...e) {
  const t = {};
  for (let n = 0; n < e.length; n++) {
    const s = e[n];
    for (const r in s)
      if (r === "class")
        t.class !== s.class && (t.class = ht([t.class, s.class]));
      else if (r === "style")
        t.style = Mt([t.style, s.style]);
      else if (hs(r)) {
        const o = t[r], i = s[r];
        i && o !== i && !(b(o) && o.includes(i)) ? t[r] = o ? [].concat(o, i) : i : i == null && o == null && // mergeProps({ 'onUpdate:modelValue': undefined }) should not retain
        // the model listener.
        !_s(r) && (t[r] = i);
      } else r !== "" && (t[r] = s[r]);
  }
  return t;
}
let xe = null;
const os = () => xe || I;
let At;
{
  const e = dt(), t = (n, s) => {
    let r;
    return (r = e[n]) || (r = e[n] = []), r.push(s), (o) => {
      r.length > 1 ? r.forEach((i) => i(o)) : r[0](o);
    };
  };
  At = t(
    "__VUE_INSTANCE_SETTERS__",
    (n) => xe = n
  ), t(
    "__VUE_SSR_SETTERS__",
    (n) => Ie = n
  );
}
const is = (e) => {
  const t = xe;
  return At(e), e.scope.on(), () => {
    e.scope.off(), At(t);
  };
};
function Zr(e) {
  return e.vnode.shapeFlag & 4;
}
let Ie = !1;
const eo = /* @__PURE__ */ Symbol();
process.env.NODE_ENV;
function cs(e) {
  return e.exposed ? e.exposeProxy || (e.exposeProxy = new Proxy(Gs(Bs(e.exposed)), {
    get(t, n) {
      if (n in t)
        return t[n];
      if (n in St)
        return St[n](e);
    },
    has(t, n) {
      return n in t || n in St;
    }
  })) : e.proxy;
}
const to = /(?:^|[-_])\w/g, no = (e) => e.replace(to, (t) => t.toUpperCase()).replace(/[-_]/g, "");
function Gt(e, t = !0) {
  return N(e) ? e.displayName || e.name : e.name || t && e.__name;
}
function ls(e, t, n = !1) {
  let s = Gt(t);
  if (!s && t.__file) {
    const r = t.__file.match(/([^/\\]+)\.\w+$/);
    r && (s = r[1]);
  }
  if (!s && e) {
    const r = (o) => {
      for (const i in o)
        if (o[i] === t)
          return i;
    };
    s = r(e.components) || e.parent && r(
      e.parent.type.components
    ) || r(e.appContext.components);
  }
  return s ? no(s) : n ? "App" : "Anonymous";
}
function as(e) {
  return N(e) && "__vccOpts" in e;
}
const ue = (e, t) => {
  const n = /* @__PURE__ */ Qs(e, t, Ie);
  if (process.env.NODE_ENV !== "production") {
    const s = os();
    s && s.appContext.config.warnRecursiveComputed && (n._warnRecursive = !0);
  }
  return n;
};
function us(e, t, n) {
  try {
    lt(-1);
    const s = arguments.length;
    return s === 2 ? T(t) && !b(t) ? Ue(t) ? G(e, null, [t]) : G(e, t) : G(e, null, t) : (s > 3 ? n = Array.prototype.slice.call(arguments, 2) : s === 3 && Ue(n) && (n = [n]), G(e, t, n));
  } finally {
    lt(1);
  }
}
function so() {
  if (process.env.NODE_ENV === "production" || typeof window > "u")
    return;
  const e = { style: "color:#3ba776" }, t = { style: "color:#1677ff" }, n = { style: "color:#f5222d" }, s = { style: "color:#eb2f96" }, r = {
    __vue_custom_formatter: !0,
    header(a) {
      if (!T(a))
        return null;
      if (a.__isVue)
        return ["div", e, "VueInstance"];
      if (/* @__PURE__ */ A(a)) {
        Ne();
        const p = a.value;
        return Se(), [
          "div",
          {},
          ["span", e, f(a)],
          "<",
          c(p),
          ">"
        ];
      } else {
        if (/* @__PURE__ */ te(a))
          return [
            "div",
            {},
            ["span", e, /* @__PURE__ */ $(a) ? "ShallowReactive" : "Reactive"],
            "<",
            c(a),
            `>${/* @__PURE__ */ z(a) ? " (readonly)" : ""}`
          ];
        if (/* @__PURE__ */ z(a))
          return [
            "div",
            {},
            ["span", e, /* @__PURE__ */ $(a) ? "ShallowReadonly" : "Readonly"],
            "<",
            c(a),
            ">"
          ];
      }
      return null;
    },
    hasBody(a) {
      return a && a.__isVue;
    },
    body(a) {
      if (a && a.__isVue)
        return [
          "div",
          {},
          ...o(a.$)
        ];
    }
  };
  function o(a) {
    const p = [];
    a.type.props && a.props && p.push(i("props", /* @__PURE__ */ _(a.props))), a.setupState !== Re && p.push(i("setup", a.setupState)), a.data !== Re && p.push(i("data", /* @__PURE__ */ _(a.data)));
    const g = l(a, "computed");
    g && p.push(i("computed", g));
    const d = l(a, "inject");
    return d && p.push(i("injected", d)), p.push([
      "div",
      {},
      [
        "span",
        {
          style: s.style + ";opacity:0.66"
        },
        "$ (internal): "
      ],
      ["object", { object: a }]
    ]), p;
  }
  function i(a, p) {
    return p = P({}, p), Object.keys(p).length ? [
      "div",
      { style: "line-height:1.25em;margin-bottom:0.6em" },
      [
        "div",
        {
          style: "color:#476582"
        },
        a
      ],
      [
        "div",
        {
          style: "padding-left:1.25em"
        },
        ...Object.keys(p).map((g) => [
          "div",
          {},
          ["span", s, g + ": "],
          c(p[g], !1)
        ])
      ]
    ] : ["span", {}];
  }
  function c(a, p = !0) {
    return typeof a == "number" ? ["span", t, a] : typeof a == "string" ? ["span", n, JSON.stringify(a)] : typeof a == "boolean" ? ["span", s, a] : T(a) ? ["object", { object: p ? /* @__PURE__ */ _(a) : a }] : ["span", n, String(a)];
  }
  function l(a, p) {
    const g = a.type;
    if (N(g))
      return;
    const d = {};
    for (const h in a.ctx)
      u(g, h, p) && (d[h] = a.ctx[h]);
    return d;
  }
  function u(a, p, g) {
    const d = a[g];
    if (b(d) && d.includes(p) || T(d) && p in d || a.extends && u(a.extends, p, g) || a.mixins && a.mixins.some((h) => u(h, p, g)))
      return !0;
  }
  function f(a) {
    return /* @__PURE__ */ $(a) ? "ShallowRef" : a.effect ? "ComputedRef" : "Ref";
  }
  window.devtoolsFormatters ? window.devtoolsFormatters.push(r) : window.devtoolsFormatters = [r];
}
const ro = process.env.NODE_ENV !== "production" ? S : ye;
process.env.NODE_ENV;
process.env.NODE_ENV;
let oo;
const dn = typeof window < "u" && window.trustedTypes;
if (dn)
  try {
    oo = /* @__PURE__ */ dn.createPolicy("vue", {
      createHTML: (e) => e
    });
  } catch (e) {
    process.env.NODE_ENV !== "production" && ro(`Error creating trusted types policy: ${e}`);
  }
process.env.NODE_ENV;
process.env.NODE_ENV;
function Pe(e, t, n, s) {
  e.addEventListener(t, n, s);
}
const hn = (e) => {
  const t = e.props["onUpdate:modelValue"] || !1;
  return b(t) ? (n) => Es(t, n) : t;
};
function io(e) {
  e.target.composing = !0;
}
function _n(e) {
  const t = e.target;
  t.composing && (t.composing = !1, t.dispatchEvent(new Event("input")));
}
const Ge = /* @__PURE__ */ Symbol("_assign"), Xe = /* @__PURE__ */ Symbol("_initialValue");
function xt(e, t, n) {
  return t && (e = e.trim()), n && (e = Nn(e)), e;
}
const gn = {
  created(e, { modifiers: { lazy: t, trim: n, number: s } }, r) {
    e.parentNode && (e.type === "text" ? e[Xe] = e.defaultValue.replace(/[\r\n]/g, "") : e.type === "textarea" && (e[Xe] = e.defaultValue.replace(/\r\n?/g, `
`))), e[Ge] = hn(r);
    const o = s || r.props && r.props.type === "number";
    Pe(e, t ? "change" : "input", (i) => {
      i.target.composing || e[Ge](xt(e.value, n, o));
    }), (n || o) && Pe(e, "change", () => {
      e.value = xt(e.value, n, o);
    }), t || (Pe(e, "compositionstart", io), Pe(e, "compositionend", _n), Pe(e, "change", _n));
  },
  // set value on mounted so it's after min/max for type="range"
  mounted(e, { value: t, modifiers: { trim: n, number: s } }) {
    const r = t ?? "", o = e[Xe];
    delete e[Xe], o !== void 0 && (e.type === "text" || e.type === "textarea") && e.value !== o ? e[Ge](xt(e.value, n, s)) : e.value = r;
  },
  beforeUpdate(e, { value: t, oldValue: n, modifiers: { lazy: s, trim: r, number: o } }, i) {
    if (e[Ge] = hn(i), e.composing) return;
    const c = (o || e.type === "number") && !/^0\d/.test(e.value) ? Nn(e.value) : e.value, l = t ?? "";
    if (c === l)
      return;
    const u = e.getRootNode();
    (u instanceof Document || u instanceof ShadowRoot) && u.activeElement === e && e.type !== "range" && (s && t === n || r && e.value.trim() === l) || (e.value = l);
  }
};
function co() {
  so();
}
process.env.NODE_ENV !== "production" && co();
const lo = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[\da-z-]+(?:\.[\da-z-]+)*)?$/i;
function ao(e, t = "package") {
  if (!lo.test(e))
    throw new Error(`[${t}] version "${e}" is not strict SemVer (MAJOR.MINOR.PATCH[-pre])`);
}
function jo(e) {
  ao(e.version, e.id);
  const t = Array.from(
    new Set(e.tools.flatMap((n) => n.permissions ?? []))
  );
  return {
    manifest: {
      formatVersion: 1,
      id: e.id,
      name: e.name,
      description: e.description,
      version: e.version,
      publisher: e.publisher ?? "shineky-official",
      license: e.license ?? "free",
      categories: e.categories,
      permissions: t,
      tools: e.tools.map((n) => ({
        id: n.id,
        name: n.name,
        description: n.description,
        keywords: n.keywords
      }))
    },
    tools: e.tools
  };
}
function ve(e, t) {
  return e[t] ?? e.zh;
}
function uo(e) {
  const t = {};
  for (const n of e ?? []) t[n.key] = n.default;
  return t;
}
const fo = { class: "skt-shell" }, po = { class: "skt-head" }, ho = { key: 0 }, _o = { class: "skt-body" }, go = /* @__PURE__ */ Jt({
  __name: "ToolShell",
  props: {
    title: {},
    description: {},
    ctx: {}
  },
  setup(e) {
    const t = e, n = ue(
      () => t.description ? ve(t.description, t.ctx.lang) : ""
    );
    return (s, r) => (D(), C("div", fo, [
      v("header", po, [
        v("h1", null, W(e.title), 1),
        n.value ? (D(), C("p", ho, W(n.value), 1)) : ae("", !0)
      ]),
      v("div", _o, [
        $r(s.$slots, "default")
      ])
    ]));
  }
}), mo = {
  key: 0,
  class: "skt-bar skt-options"
}, vo = {
  key: 0,
  class: "skt-field"
}, yo = ["value", "onChange"], bo = ["value"], Eo = {
  key: 1,
  class: "skt-field"
}, wo = ["type", "value", "placeholder", "onInput"], No = {
  key: 2,
  class: "skt-field"
}, So = ["value", "min", "max", "step", "onChange"], xo = {
  key: 3,
  class: "skt-field"
}, Oo = ["aria-checked", "onClick"], Do = { class: "skt-pane" }, Vo = { class: "skt-pane-head" }, To = { class: "skt-pane-count" }, Ro = ["placeholder"], ko = {
  key: 0,
  class: "skt-middle"
}, Co = ["disabled"], Io = { class: "skt-pane" }, $o = { class: "skt-pane-head" }, Ao = { class: "skt-pane-count" }, Po = {
  key: 0,
  class: "skt-pane-stats"
}, Mo = ["disabled"], Fo = ["disabled"], Ho = {
  key: 1,
  class: "skt-error"
}, fs = /* @__PURE__ */ Jt({
  __name: "TransformTool",
  props: {
    spec: {},
    ctx: {}
  },
  setup(e, { expose: t }) {
    const n = e, s = /* @__PURE__ */ ce(""), r = /* @__PURE__ */ ce(""), o = /* @__PURE__ */ ce(""), i = /* @__PURE__ */ ce(""), c = /* @__PURE__ */ ce(!1), l = /* @__PURE__ */ ce(uo(n.spec.options));
    let u, f = 0;
    const a = ue(() => ve(n.spec.name, n.ctx.lang)), p = ue(
      () => n.spec.placeholder ? ve(n.spec.placeholder, n.ctx.lang) : ""
    ), g = ue(
      () => n.spec.runLabel ? ve(n.spec.runLabel, n.ctx.lang) : "运行"
    ), d = ue(() => n.spec.manual === !0), h = ue(
      () => !n.spec.simple && (n.spec.options?.length ?? 0) > 0
    ), k = ue(() => s.value.length === 0 ? "" : `${s.value.length}`), R = ue(() => r.value.length === 0 ? "" : `${r.value.length}`);
    function M(L) {
      return ve(L.label, n.ctx.lang);
    }
    async function O() {
      if (!s.value) {
        r.value = "", o.value = "", i.value = "";
        return;
      }
      const L = ++f;
      c.value = !0;
      try {
        const x = await n.spec.run({
          input: s.value,
          options: { ...l.value },
          ctx: n.ctx
        });
        if (L !== f) return;
        r.value = x.output, i.value = x.stats ?? "", o.value = "";
      } catch (x) {
        if (L !== f) return;
        o.value = x instanceof Error ? x.message : String(x), r.value = "", i.value = "";
      } finally {
        L === f && (c.value = !1);
      }
    }
    function q() {
      d.value || (window.clearTimeout(u), u = window.setTimeout(O, 140));
    }
    wr([s, l], q, { deep: !0 });
    function w() {
      s.value = "", r.value = "", o.value = "", i.value = "";
    }
    function ne() {
      n.spec.sample != null && (s.value = n.spec.sample, d.value && O());
    }
    async function m() {
      if (!r.value) return;
      const L = await n.ctx.clipboard.writeText(r.value);
      n.ctx.toast(L ? "已复制" : "复制失败");
    }
    async function j() {
      const L = await n.ctx.clipboard.readText();
      L && (s.value = L);
    }
    function $e() {
      r.value && (s.value = r.value);
    }
    function se(L, x) {
      l.value = { ...l.value, [L]: x };
    }
    return Cr(() => {
      s.value && O();
    }), t({ execute: O }), (L, x) => (D(), at(go, {
      title: a.value,
      description: e.spec.description,
      ctx: e.ctx
    }, {
      default: vr(() => [
        h.value ? (D(), C("div", mo, [
          (D(!0), C(le, null, ln(e.spec.options, (E) => (D(), C(le, {
            key: E.key
          }, [
            E.type === "select" ? (D(), C("label", vo, [
              v("span", null, W(M(E)), 1),
              v("select", {
                value: String(l.value[E.key]),
                onChange: (Q) => se(E.key, Q.target.value)
              }, [
                (D(!0), C(le, null, ln(E.choices, (Q) => (D(), C("option", {
                  key: Q.value,
                  value: Q.value
                }, W(kt(ve)(Q.label, e.ctx.lang)), 9, bo))), 128))
              ], 40, yo)
            ])) : E.type === "text" ? (D(), C("label", Eo, [
              v("span", null, W(M(E)), 1),
              v("input", {
                type: E.secret ? "password" : "text",
                value: String(l.value[E.key] ?? ""),
                placeholder: E.placeholder ? kt(ve)(E.placeholder, e.ctx.lang) : "",
                onInput: (Q) => se(E.key, Q.target.value)
              }, null, 40, wo)
            ])) : E.type === "number" ? (D(), C("label", No, [
              v("span", null, W(M(E)), 1),
              v("input", {
                type: "number",
                value: Number(l.value[E.key]),
                min: E.min,
                max: E.max,
                step: E.step ?? 1,
                onChange: (Q) => se(E.key, Number(Q.target.value))
              }, null, 40, So)
            ])) : E.type === "boolean" ? (D(), C("label", xo, [
              v("button", {
                type: "button",
                class: "skt-switch",
                role: "switch",
                "aria-checked": !!l.value[E.key],
                onClick: (Q) => se(E.key, !l.value[E.key])
              }, null, 8, Oo),
              v("span", null, W(M(E)), 1)
            ])) : ae("", !0)
          ], 64))), 128))
        ])) : ae("", !0),
        v("div", {
          class: ht(["skt-panes", { "has-error": o.value }])
        }, [
          v("section", Do, [
            v("div", Vo, [
              x[2] || (x[2] = v("span", { class: "skt-pane-label" }, "输入", -1)),
              v("span", To, W(k.value), 1),
              x[3] || (x[3] = v("span", { class: "spacer" }, null, -1)),
              e.spec.sample != null ? (D(), C("button", {
                key: 0,
                class: "skt-btn ghost",
                type: "button",
                onClick: ne
              }, "示例")) : ae("", !0),
              v("button", {
                class: "skt-btn ghost",
                type: "button",
                onClick: j
              }, "粘贴"),
              v("button", {
                class: "skt-btn ghost",
                type: "button",
                onClick: w
              }, "清空")
            ]),
            rn(v("textarea", {
              "onUpdate:modelValue": x[0] || (x[0] = (E) => s.value = E),
              class: "skt-textarea",
              placeholder: p.value,
              spellcheck: "false"
            }, null, 8, Ro), [
              [gn, s.value]
            ])
          ]),
          e.spec.simple ? ae("", !0) : (D(), C("div", ko, [
            v("button", {
              class: "skt-btn",
              type: "button",
              title: "交换输入输出",
              disabled: !r.value,
              onClick: $e
            }, "⇄", 8, Co)
          ])),
          v("section", Io, [
            v("div", $o, [
              x[4] || (x[4] = v("span", { class: "skt-pane-label" }, "输出", -1)),
              v("span", Ao, W(R.value), 1),
              i.value ? (D(), C("span", Po, W(i.value), 1)) : ae("", !0),
              x[5] || (x[5] = v("span", { class: "spacer" }, null, -1)),
              d.value ? (D(), C("button", {
                key: 1,
                class: "skt-btn primary",
                type: "button",
                disabled: c.value || !s.value,
                onClick: O
              }, W(g.value), 9, Mo)) : ae("", !0),
              v("button", {
                class: "skt-btn",
                type: "button",
                disabled: !r.value,
                onClick: m
              }, "复制", 8, Fo)
            ]),
            rn(v("textarea", {
              "onUpdate:modelValue": x[1] || (x[1] = (E) => r.value = E),
              class: "skt-textarea",
              readonly: "",
              spellcheck: "false"
            }, null, 512), [
              [gn, r.value]
            ])
          ])
        ], 2),
        o.value ? (D(), C("div", Ho, W(o.value), 1)) : ae("", !0)
      ]),
      _: 1
    }, 8, ["title", "description", "ctx"]));
  }
});
function Lo(e) {
  if (e.kind === "transform") {
    const t = fs;
    return /* @__PURE__ */ cn(async () => ({
      name: "SkTransformMount",
      props: { ctx: { type: Object, required: !0 } },
      setup(n) {
        return () => us(t, { spec: e, ctx: n.ctx });
      }
    }));
  }
  return /* @__PURE__ */ cn(e.component);
}
function Wo(e, t) {
  if (e.kind !== "transform")
    throw new Error("mountTransform expects a transform tool");
  return {
    name: "SkToolMount",
    setup() {
      return () => us(fs, { spec: e, ctx: t });
    }
  };
}
export {
  go as ToolShell,
  fs as TransformTool,
  ao as assertSemVer,
  uo as defaultOptions,
  jo as definePackage,
  ve as localize,
  Wo as mountTransform,
  Lo as toolComponent
};
//# sourceMappingURL=index.js.map
