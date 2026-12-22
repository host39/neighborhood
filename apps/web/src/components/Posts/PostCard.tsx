import type { PostResponse } from "@neighborhood/contracts";
import { deletePost } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Avatar } from "@web/components/Lists/Avatar";
import { Pill } from "@web/components/Lists/Pill";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { formatMoment } from "@web/format";
import { touch } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const PostCard: FC<{ post: PostResponse }> = ({ post }) => {
  const { user, isAdministrator } = useSession();
  const [isDeleting, setIsDeleting] = useState(false);
  const author = post.authorName ?? "Former Neighbor";
  return (
    <li className={`card ${post.announcement ? "border-accent" : ""}`}>
      <div className="flex items-center gap-2.5">
        <Avatar name={author} />
        <p className="min-w-0 flex-1">
          <span className="font-medium break-words">{author}</span>{" "}
          <span className="text-xs text-muted">{formatMoment(post.createdAt)}</span>
        </p>
        {post.announcement && <Pill tone="good">Announcement</Pill>}
        {(isAdministrator || post.authorId === user.id) && (
          <Button
            variant="icon"
            aria-label={`Delete ${post.title}`}
            onClick={() => setIsDeleting(true)}
          >
            <LineIcon name="trash" className="size-4" />
          </Button>
        )}
      </div>
      <h2 className="section-heading mt-3 break-words">{post.title}</h2>
      <p className="mt-1 break-words whitespace-pre-wrap">{post.body}</p>
      {isDeleting && (
        <FormDialog
          title="Delete This Post?"
          action="Delete"
          isDanger
          onSubmit={async () => {
            await deletePost(post.id);
            touch("posts");
          }}
          onClose={() => setIsDeleting(false)}
        >
          <p>Nobody will see it any more.</p>
        </FormDialog>
      )}
    </li>
  );
};
