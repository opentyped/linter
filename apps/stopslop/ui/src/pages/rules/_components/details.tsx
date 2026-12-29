import type { SpecNode } from '@/_components/status';

import { limit, noDependencies } from './limits';
import { label, type Rule, type Scope } from './model';
import { Reference } from './reference';

export type Jump = {
  layer: (s: Scope) => void;
  rule: (name: string) => void;
  source: (line: number) => void;
};

function Line({ node, jump }: { node: SpecNode; jump: Jump }) {
  return (
    <button
      className="line"
      aria-label={`View source line ${node.line}`}
      onClick={() => {
        jump.source(node.line);
      }}
    >
      L{node.line}
    </button>
  );
}

type SettingProps = { node: SpecNode; jump: Jump; rule?: string; link?: boolean };

function Setting({ node, jump, rule = node.name, link = false }: SettingProps) {
  const { hint, reason, ...props } = node.props;
  const boundary = limit(node, rule);
  return (
    <>
      <div className="setting">
        {link ? (
          <button
            onClick={() => {
              jump.rule(node.name);
            }}
          >
            <b>{node.name}</b>
          </button>
        ) : (
          <b>{node.name}</b>
        )}
        {node.args.map((arg, i) => (
          <code key={i}>{arg || '""'}</code>
        ))}
        {Object.entries(props).map(([name, value]) => (
          <code key={name}>
            {name}={value || '""'}
          </code>
        ))}
        <Line node={node} jump={jump} />
      </div>
      {boundary && <p className="limit">{boundary}</p>}
      {hint !== undefined && <p className="note">Hint · {hint || '""'}</p>}
      {reason !== undefined && <p className="note">Reason · {reason || '""'}</p>}
      {!!node.children.length && (
        <ul className="nested">
          {node.children.map((child, i) => (
            <li key={i}>
              <Setting node={child} jump={jump} rule={rule} />
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

export function RuleDetails({ rule, jump }: { rule: Rule; jump: Jump }) {
  const runs = rule.declarations.some((node) => node.children.some((c) => c.name === 'run'));
  return (
    <>
      <div className="summary">
        <h3>{rule.name}</h3>
        <Reference rule={rule} />
        {!!rule.declarations.length && (
          <>
            <h4>Declaration</h4>
            {rule.declarations.map((node, i) => (
              <Setting key={i} node={node} jump={jump} />
            ))}
            {runs && <p className="note">Automatic checks skip rules that run programs.</p>}
          </>
        )}
      </div>
      <div className="settings">
        <h4>Configured in stopslop.spec · {rule.entries.length}</h4>
        {!rule.entries.length && <p>No settings for this rule.</p>}
        <div className="entries">
          {rule.entries.map(({ scope, node }, i) => (
            <section key={i}>
              <LayerLink target={scope} name={label(scope)} jump={jump} />
              <Setting node={node} jump={jump} />
            </section>
          ))}
        </div>
      </div>
    </>
  );
}

type Props = { scope: Scope; layers: Scope[]; jump: Jump };

function LayerLink({
  target,
  name,
  jump,
}: {
  target: Scope | undefined;
  name: string;
  jump: Jump;
}) {
  if (!target) return <code>{name}</code>;
  return (
    <button
      onClick={() => {
        jump.layer(target);
      }}
    >
      {name}
    </button>
  );
}

function Dependencies({ scope, layers, jump }: Props) {
  const uses = scope.settings.filter((n) => n.name === 'uses');
  const parent = scope.path.slice(0, -1);
  const links = uses
    .flatMap((n) => n.args)
    .map((name, i) => {
      const target = layers.find((s) => label(s) === [...parent, name].join('/'));
      return <LayerLink key={i} target={target} name={name} jump={jump} />;
    });
  return (
    <>
      <h4>Allowed dependencies</h4>
      {!uses.length ? (
        <small>No uses constraint here.</small>
      ) : !links.length ? (
        <small>{noDependencies}</small>
      ) : (
        <div className="tags">{links}</div>
      )}
    </>
  );
}

export function LayerDetails({ scope, layers, jump }: Props) {
  const { layer, description, settings } = scope;
  const children = layers.filter(
    (s) =>
      s.path.length === scope.path.length + 1 && scope.path.every((name, i) => s.path[i] === name),
  );
  return (
    <>
      <div className="summary">
        <div className="setting">
          <h3>{label(scope)}</h3>
          {layer && <Line node={layer} jump={jump} />}
        </div>
        {description && (
          <p>
            {description.args.join(' · ')} <Line node={description} jump={jump} />
          </p>
        )}
        {layer && (
          <>
            <h4>Path patterns{scope.path.length > 1 ? ' relative to parent' : ''}</h4>
            <div className="tags">
              {layer.args.slice(1).map((path, i) => (
                <code key={i}>{path}</code>
              ))}
            </div>
            <Dependencies {...{ scope, layers, jump }} />
          </>
        )}
        {!!children.length && (
          <>
            <h4>Layers · {children.length}</h4>
            <div className="tags">
              {children.map((child, i) => (
                <LayerLink
                  key={i}
                  target={child}
                  name={child.path.at(-1) ?? label(child)}
                  jump={jump}
                />
              ))}
            </div>
          </>
        )}
      </div>
      <div className="settings">
        <h4>Local settings · {settings.length}</h4>
        {!settings.length && <small>No settings at this level.</small>}
        <div className="entries">
          {settings.map((node, i) => (
            <section key={i}>
              <Setting node={node} jump={jump} link />
            </section>
          ))}
        </div>
      </div>
    </>
  );
}
