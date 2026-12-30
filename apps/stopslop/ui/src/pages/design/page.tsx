import Hub from '@mui/icons-material/HubOutlined';
import Pending from '@mui/icons-material/PendingActionsOutlined';
import Questions from '@mui/icons-material/QuestionAnswerOutlined';
import Refresh from '@mui/icons-material/Refresh';
import { Alert, Button, IconButton, LinearProgress } from '@mui/material';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';

import { useKnowledge } from '@/_components/design/knowledge';
import { GraphStatus } from '@/_components/design/tabs';
import { Status } from '@/_components/status';
import { graphPath } from '@/api/routes';

import { Details } from './details';
import { Diagram } from './diagram';
import { Editor } from './edit';
import { GraphControls } from './manage';
import { type DialogChoice, graphFile, refreshGraph, review, type View } from './model';
import * as S from './styles';

type Props = {
  view: View;
  reload: () => void;
  open: (dialog: DialogChoice) => void;
};

function Header({ view, open, reload }: Props) {
  const questions = view.graph.questions?.length ?? 0;
  const { total } = review(view);
  return (
    <S.Header>
      <GraphControls {...{ view, reload }} />
      <nav aria-label="Graph actions">
        {!!questions && (
          <Button
            title="Open questions"
            aria-label="Open questions"
            startIcon={<Questions />}
            onClick={() => {
              open('questions');
            }}
          >
            <span>Questions</span>
          </Button>
        )}
        {!!total && (
          <Button
            title="Review"
            aria-label="Review"
            startIcon={<Pending />}
            color="warning"
            onClick={() => {
              open('review');
            }}
          >
            <span>Review</span>
          </Button>
        )}
        <IconButton title={refreshGraph} aria-label={refreshGraph} size="small" onClick={reload}>
          <Refresh fontSize="small" />
        </IconButton>
      </nav>
    </S.Header>
  );
}

export function KnowledgeGraph({ detail }: { detail: string }) {
  const { view, error, refresh, pending, depth, reload } = useKnowledge();
  if (!view) return <GraphStatus path="/graph" {...{ error, reload }} />;
  return (
    <Graph key={graphPath(view)} {...{ view, detail, error, refresh, pending, depth, reload }} />
  );
}

function Graph({
  view,
  detail,
  error,
  refresh,
  pending,
  depth,
  reload,
}: ReturnType<typeof useKnowledge> & {
  view: View;
  detail: string;
}) {
  const [dialog, open] = useState<DialogChoice>();
  const navigate = useNavigate();
  const selected =
    Object.hasOwn(view.graph.assertions, detail) || Object.hasOwn(view.concepts, detail);
  const row = view.projection.edges.find((edge) => edge.members.includes(detail));

  function saved(id?: string) {
    open(undefined);
    reload();
    if (id !== undefined) void navigate(graphPath(view, id));
  }

  return (
    <S.Page aria-busy={pending}>
      <div>
        <Header {...{ view, open, reload }} />
        {pending && <LinearProgress aria-label="Updating graph" />}
        {error && <Status error={error} retry={reload} />}
        {detail && !selected && !pending && (
          <Alert severity="warning">
            This selection is no longer in the graph.{' '}
            <Link to={graphPath(view)}>Clear selection</Link>
          </Alert>
        )}
      </div>
      <S.Workspace>
        {view.projection.edges.length ? (
          <Diagram {...{ view, depth, refresh }} focus={detail} />
        ) : (
          <S.Start>
            <Hub />
            <strong>No relationships yet</strong>
            {!view.version && (
              <span>
                Ask your agent to run the <Link to="/workflows/knowledge">knowledge workflow</Link>{' '}
                on your Goal for “{view.graph_name}”.
              </span>
            )}
            <code>{graphFile(view.graph_name, view.version)}</code>
          </S.Start>
        )}
        {selected && (
          <S.Panel key={detail} aria-label="Graph details">
            <Details {...{ view, open, row, reload }} id={detail} />
          </S.Panel>
        )}
      </S.Workspace>
      {dialog && (
        <Editor
          {...{ dialog, view, saved, reload }}
          close={() => {
            open(undefined);
          }}
        />
      )}
    </S.Page>
  );
}
