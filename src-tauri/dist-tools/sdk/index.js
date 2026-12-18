import { defineComponent as A, computed as k, openBlock as a, createElementBlock as u, createElementVNode as n, toDisplayString as p, createCommentVNode as h, renderSlot as K, ref as f, watch as Q, onMounted as W, createBlock as X, withCtx as Y, Fragment as S, renderList as M, unref as V, normalizeClass as Z, withDirectives as E, vModelText as O, h as L, defineAsyncComponent as z } from "http://ext-asset.localhost/_shared/vue/index.js";
const ee = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[\da-z-]+(?:\.[\da-z-]+)*)?$/i;
function te(e, o = "package") {
  if (!ee.test(e))
    throw new Error(`[${o}] version "${e}" is not strict SemVer (MAJOR.MINOR.PATCH[-pre])`);
}
function ze(e) {
  te(e.version, e.id);
  const o = Array.from(
    new Set(e.tools.flatMap((t) => t.permissions ?? []))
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
      permissions: o,
      tools: e.tools.map((t) => ({
        id: t.id,
        name: t.name,
        description: t.description,
        keywords: t.keywords,
        ...t.icon ? { icon: t.icon } : {}
      }))
    },
    tools: e.tools
  };
}
function y(e, o) {
  return e[o] ?? e.zh;
}
function se(e) {
  const o = {};
  for (const t of e ?? []) o[t.key] = t.default;
  return o;
}
const ne = { class: "skt-shell" }, le = { class: "skt-head" }, oe = { key: 0 }, ae = { class: "skt-body" }, ue = /* @__PURE__ */ A({
  __name: "ToolShell",
  props: {
    title: {},
    description: {},
    ctx: {}
  },
  setup(e) {
    const o = e, t = k(
      () => o.description ? y(o.description, o.ctx.lang) : ""
    );
    return (c, i) => (a(), u("div", ne, [
      n("header", le, [
        n("h1", null, p(e.title), 1),
        t.value ? (a(), u("p", oe, p(t.value), 1)) : h("", !0)
      ]),
      n("div", ae, [
        K(c.$slots, "default")
      ])
    ]));
  }
}), ce = {
  key: 0,
  class: "skt-bar skt-options"
}, ie = {
  key: 0,
  class: "skt-field"
}, re = ["value", "onChange"], pe = ["value"], de = {
  key: 1,
  class: "skt-field"
}, ve = ["type", "value", "placeholder", "onInput"], ke = {
  key: 2,
  class: "skt-field"
}, he = ["value", "min", "max", "step", "onChange"], me = {
  key: 3,
  class: "skt-field"
}, ye = ["aria-checked", "onClick"], be = { class: "skt-pane" }, fe = { class: "skt-pane-head" }, xe = { class: "skt-pane-count" }, _e = ["placeholder"], we = {
  key: 0,
  class: "skt-middle"
}, ge = ["disabled"], Ce = { class: "skt-pane" }, Te = { class: "skt-pane-head" }, Se = { class: "skt-pane-count" }, $e = {
  key: 0,
  class: "skt-pane-stats"
}, Me = ["disabled"], Ve = ["disabled"], Ee = {
  key: 1,
  class: "skt-error"
}, N = /* @__PURE__ */ A({
  __name: "TransformTool",
  props: {
    spec: {},
    ctx: {}
  },
  setup(e, { expose: o }) {
    const t = e, c = f(""), i = f(""), m = f(""), b = f(""), C = f(!1), v = f(se(t.spec.options));
    let $, _ = 0;
    const B = k(() => y(t.spec.name, t.ctx.lang)), I = k(
      () => t.spec.placeholder ? y(t.spec.placeholder, t.ctx.lang) : ""
    ), R = k(
      () => t.spec.runLabel ? y(t.spec.runLabel, t.ctx.lang) : "运行"
    ), T = k(() => t.spec.manual === !0), D = k(
      () => !t.spec.simple && (t.spec.options?.length ?? 0) > 0
    ), P = k(() => c.value.length === 0 ? "" : `${c.value.length}`), U = k(() => i.value.length === 0 ? "" : `${i.value.length}`);
    function w(r) {
      return y(r.label, t.ctx.lang);
    }
    async function x() {
      if (!c.value) {
        i.value = "", m.value = "", b.value = "";
        return;
      }
      const r = ++_;
      C.value = !0;
      try {
        const l = await t.spec.run({
          input: c.value,
          options: { ...v.value },
          ctx: t.ctx
        });
        if (r !== _) return;
        i.value = l.output, b.value = l.stats ?? "", m.value = "";
      } catch (l) {
        if (r !== _) return;
        m.value = l instanceof Error ? l.message : String(l), i.value = "", b.value = "";
      } finally {
        r === _ && (C.value = !1);
      }
    }
    function j() {
      T.value || (window.clearTimeout($), $ = window.setTimeout(x, 140));
    }
    Q([c, v], j, { deep: !0 });
    function q() {
      c.value = "", i.value = "", m.value = "", b.value = "";
    }
    function F() {
      t.spec.sample != null && (c.value = t.spec.sample, T.value && x());
    }
    async function H() {
      if (!i.value) return;
      const r = await t.ctx.clipboard.writeText(i.value);
      t.ctx.toast(r ? "已复制" : "复制失败");
    }
    async function J() {
      const r = await t.ctx.clipboard.readText();
      r && (c.value = r);
    }
    function G() {
      i.value && (c.value = i.value);
    }
    function g(r, l) {
      v.value = { ...v.value, [r]: l };
    }
    return W(() => {
      c.value && x();
    }), o({ execute: x }), (r, l) => (a(), X(ue, {
      title: B.value,
      description: e.spec.description,
      ctx: e.ctx
    }, {
      default: Y(() => [
        D.value ? (a(), u("div", ce, [
          (a(!0), u(S, null, M(e.spec.options, (s) => (a(), u(S, {
            key: s.key
          }, [
            s.type === "select" ? (a(), u("label", ie, [
              n("span", null, p(w(s)), 1),
              n("select", {
                value: String(v.value[s.key]),
                onChange: (d) => g(s.key, d.target.value)
              }, [
                (a(!0), u(S, null, M(s.choices, (d) => (a(), u("option", {
                  key: d.value,
                  value: d.value
                }, p(V(y)(d.label, e.ctx.lang)), 9, pe))), 128))
              ], 40, re)
            ])) : s.type === "text" ? (a(), u("label", de, [
              n("span", null, p(w(s)), 1),
              n("input", {
                type: s.secret ? "password" : "text",
                value: String(v.value[s.key] ?? ""),
                placeholder: s.placeholder ? V(y)(s.placeholder, e.ctx.lang) : "",
                onInput: (d) => g(s.key, d.target.value)
              }, null, 40, ve)
            ])) : s.type === "number" ? (a(), u("label", ke, [
              n("span", null, p(w(s)), 1),
              n("input", {
                type: "number",
                value: Number(v.value[s.key]),
                min: s.min,
                max: s.max,
                step: s.step ?? 1,
                onChange: (d) => g(s.key, Number(d.target.value))
              }, null, 40, he)
            ])) : s.type === "boolean" ? (a(), u("label", me, [
              n("button", {
                type: "button",
                class: "skt-switch",
                role: "switch",
                "aria-checked": !!v.value[s.key],
                onClick: (d) => g(s.key, !v.value[s.key])
              }, null, 8, ye),
              n("span", null, p(w(s)), 1)
            ])) : h("", !0)
          ], 64))), 128))
        ])) : h("", !0),
        n("div", {
          class: Z(["skt-panes", { "has-error": m.value }])
        }, [
          n("section", be, [
            n("div", fe, [
              l[2] || (l[2] = n("span", { class: "skt-pane-label" }, "输入", -1)),
              n("span", xe, p(P.value), 1),
              l[3] || (l[3] = n("span", { class: "spacer" }, null, -1)),
              e.spec.sample != null ? (a(), u("button", {
                key: 0,
                class: "skt-btn ghost",
                type: "button",
                onClick: F
              }, "示例")) : h("", !0),
              n("button", {
                class: "skt-btn ghost",
                type: "button",
                onClick: J
              }, "粘贴"),
              n("button", {
                class: "skt-btn ghost",
                type: "button",
                onClick: q
              }, "清空")
            ]),
            E(n("textarea", {
              "onUpdate:modelValue": l[0] || (l[0] = (s) => c.value = s),
              class: "skt-textarea",
              placeholder: I.value,
              spellcheck: "false"
            }, null, 8, _e), [
              [O, c.value]
            ])
          ]),
          e.spec.simple ? h("", !0) : (a(), u("div", we, [
            n("button", {
              class: "skt-btn",
              type: "button",
              title: "交换输入输出",
              disabled: !i.value,
              onClick: G
            }, "⇄", 8, ge)
          ])),
          n("section", Ce, [
            n("div", Te, [
              l[4] || (l[4] = n("span", { class: "skt-pane-label" }, "输出", -1)),
              n("span", Se, p(U.value), 1),
              b.value ? (a(), u("span", $e, p(b.value), 1)) : h("", !0),
              l[5] || (l[5] = n("span", { class: "spacer" }, null, -1)),
              T.value ? (a(), u("button", {
                key: 1,
                class: "skt-btn primary",
                type: "button",
                disabled: C.value || !c.value,
                onClick: x
              }, p(R.value), 9, Me)) : h("", !0),
              n("button", {
                class: "skt-btn",
                type: "button",
                disabled: !i.value,
                onClick: H
              }, "复制", 8, Ve)
            ]),
            E(n("textarea", {
              "onUpdate:modelValue": l[1] || (l[1] = (s) => i.value = s),
              class: "skt-textarea",
              readonly: "",
              spellcheck: "false"
            }, null, 512), [
              [O, i.value]
            ])
          ])
        ], 2),
        m.value ? (a(), u("div", Ee, p(m.value), 1)) : h("", !0)
      ]),
      _: 1
    }, 8, ["title", "description", "ctx"]));
  }
});
function Ae(e) {
  if (e.kind === "transform") {
    const o = N;
    return z(async () => ({
      name: "SkTransformMount",
      props: { ctx: { type: Object, required: !0 } },
      setup(t) {
        return () => L(o, { spec: e, ctx: t.ctx });
      }
    }));
  }
  return z(e.component);
}
function Le(e, o) {
  if (e.kind !== "transform")
    throw new Error("mountTransform expects a transform tool");
  return {
    name: "SkToolMount",
    setup() {
      return () => L(N, { spec: e, ctx: o });
    }
  };
}
export {
  ue as ToolShell,
  N as TransformTool,
  te as assertSemVer,
  se as defaultOptions,
  ze as definePackage,
  y as localize,
  Le as mountTransform,
  Ae as toolComponent
};
//# sourceMappingURL=index.js.map
