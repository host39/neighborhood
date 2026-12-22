import type { PostResponse } from "@neighborhood/contracts";
import { Pill } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { formatMoment } from "@web/format";
import path from "@web/routes/path";
import type { FC } from "react";

export const PostRow: FC<{ post: PostResponse }> = ({ post }) => (
  <Row
    to={path.posts}
    title={post.title}
    detail={`${post.authorName ?? "Former Neighbor"}, ${formatMoment(post.createdAt)}`}
    end={post.announcement && <Pill tone="good">Announcement</Pill>}
  />
);
