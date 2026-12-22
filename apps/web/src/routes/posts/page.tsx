import { fetchPosts } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { PostCard } from "@web/components/Posts/PostCard";
import { PostDialog } from "@web/components/Posts/PostDialog";
import { useList } from "@web/hooks/useList";
import { useLive } from "@web/live/events";
import { type FC, useState } from "react";

const PostsPage: FC = () => {
  const [isWriting, setIsWriting] = useState(false);
  const posts = useList("posts", fetchPosts, useLive("posts"));
  return (
    <Page>
      <PageTitle page="Posts" />
      <PageHeader
        title="Posts"
        actions={
          <Button onClick={() => setIsWriting(true)}>
            <LineIcon name="plus" className="size-4" />
            New Post
          </Button>
        }
      />
      <ListView list={posts} empty="No Posts Yet" className="flex max-w-2xl flex-col gap-3">
        {(post) => <PostCard key={post.id} post={post} />}
      </ListView>
      {isWriting && <PostDialog onClose={() => setIsWriting(false)} />}
    </Page>
  );
};

export default PostsPage;
