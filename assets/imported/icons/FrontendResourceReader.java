package frontend.icons;

import java.io.InputStream;
import kotlin.Metadata;
import kotlin.ResultKt;
import kotlin.Unit;
import kotlin.coroutines.Continuation;
import kotlin.coroutines.CoroutineContext;
import kotlin.coroutines.intrinsics.IntrinsicsKt;
import kotlin.jvm.functions.Function2;
import kotlin.jvm.internal.DefaultConstructorMarker;
import kotlinx.coroutines.BuildersKt;
import kotlinx.coroutines.CoroutineScope;
import kotlinx.coroutines.Dispatchers;
import noria.ui.ResourceReader;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

@Metadata(
   mv = {2, 0, 0},
   k = 1,
   xi = 48,
   d1 = {"\u0000\u001a\n\u0002\u0018\u0002\n\u0002\u0018\u0002\n\u0002\b\u0003\n\u0002\u0010\u0012\n\u0000\n\u0002\u0010\u000e\n\u0002\b\u0003\u0018\u0000 \t2\u00020\u0001:\u0001\tB\u0007¢\u0006\u0004\b\u0002\u0010\u0003J\u0018\u0010\u0004\u001a\u0004\u0018\u00010\u00052\u0006\u0010\u0006\u001a\u00020\u0007H\u0096@¢\u0006\u0002\u0010\b¨\u0006\n"},
   d2 = {"Lfrontend/icons/FrontendResourceReader;", "Lnoria/ui/ResourceReader;", "<init>", "()V", "read", "", "resourcePath", "", "(Ljava/lang/String;Lkotlin/coroutines/Continuation;)Ljava/lang/Object;", "Companion", "frontend-resources"}
)
public final class FrontendResourceReader implements ResourceReader {
   @NotNull
   public static final FrontendResourceReader.Companion Companion = new FrontendResourceReader.Companion(null);
   @NotNull
   public static final String fontsResourcePrefix = "/frontend/fonts";

   public FrontendResourceReader() {
   }

   @Nullable
   public Object read(@NotNull String resourcePath, @NotNull Continuation<? super byte[]> $completion) {      class Anon$1 implements Function2<CoroutineScope, Continuation<byte[]>, Object> {
         Anon$1(Continuation<?> $completionx) {
            super();
         }

         int label;

         public final Object invokeSuspend(Object $result) {
            IntrinsicsKt.getCOROUTINE_SUSPENDED();
            switch (this.label) {
               case 0:
                  ResultKt.throwOnFailure($result);
                  InputStream var10000 = FrontendResourceReader.class.getResourceAsStream(resourcePath);
                  return var10000 != null ? var10000.readAllBytes() : null;
               default:
                  throw new IllegalStateException("call to 'resume' before 'invoke' with coroutine");
            }
         }

         public final Continuation<Unit> create(Object value, Continuation<?> $completionx) {
            return (Continuation<Unit>)(new Anon$1($completionx));
         }

         public final Object invoke(CoroutineScope p1, Continuation<byte[]> p2) {
            return ((kotlin.coroutines.jvm.internal.ContinuationImpl)this.create(p1, p2)).invokeSuspend(Unit.INSTANCE);
         }
      
      }

      return BuildersKt.withContext((CoroutineContext)Dispatchers.getIO(), (Function2)(new Anon$1(null)), $completion);
   }

   @Metadata(
      mv = {2, 0, 0},
      k = 1,
      xi = 48,
      d1 = {"\u0000\u0012\n\u0002\u0018\u0002\n\u0002\u0010\u0000\n\u0002\b\u0003\n\u0002\u0010\u000e\n\u0000\b\u0086\u0003\u0018\u00002\u00020\u0001B\t\b\u0002¢\u0006\u0004\b\u0002\u0010\u0003R\u000e\u0010\u0004\u001a\u00020\u0005X\u0086T¢\u0006\u0002\n\u0000¨\u0006\u0006"},
      d2 = {"Lfrontend/icons/FrontendResourceReader$Companion;", "", "<init>", "()V", "fontsResourcePrefix", "", "frontend-resources"}
   )
   public static final class Companion {
      private Companion() {
      }

      // $VF: synthetic method
      public Companion(DefaultConstructorMarker $constructor_marker) {
         this();
      }
   }
}
