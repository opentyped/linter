import { Alert } from '@mui/material';
import { useState } from 'react';
import { Link } from 'react-router';

import type { DesignPage } from '@/_components/design/knowledge';
import { ontologySelection } from '@/_components/design/selection';
import { Status } from '@/_components/status';
import { ontologyPath } from '@/api/routes';

import { Editor } from './editor';
import * as S from './styles';

export default function Ontology({ detail, view, error, reload, pending }: DesignPage) {
  const [creating, create] = useState(false);
  const { keys, name, definition } = ontologySelection(view, detail);
  const fresh = creating || !keys.length;
  return (
    <S.Page aria-busy={pending}>
      {error && <Status error={error} retry={reload} />}
      {fresh || definition ? (
        <Editor
          key={fresh ? '' : name}
          name={fresh ? '' : name}
          {...{ view, reload, keys }}
          create={() => {
            create(true);
          }}
          close={() => {
            create(false);
          }}
        />
      ) : (
        <Alert severity="warning">
          No ontology named “{name}”. <Link to={ontologyPath()}>See available ontologies</Link>
        </Alert>
      )}
    </S.Page>
  );
}
