import Alert from '@mui/material/Alert';

import { Studio } from '@/_components/studio';
import { validId } from '@/_components/studio/model';
import { draftGuard, useReplace, useRoute } from '@/route';

export default function Skills() {
  const { detail } = useRoute();
  const replace = useReplace();
  if (detail && !validId(detail, 'skill'))
    return <Alert severity="warning">Invalid skill link.</Alert>;
  return (
    <Studio
      views={['skill']}
      guard={draftGuard}
      entry={detail ? { view: 'skill', id: detail } : undefined}
      onSelection={({ id }) => {
        replace(typeof id === 'string' ? '/skills/' + id : '/skills');
      }}
    />
  );
}
