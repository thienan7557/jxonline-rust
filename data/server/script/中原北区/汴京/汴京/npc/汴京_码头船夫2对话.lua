--中原北区 汴京府 码头船夫2对话
--suyu
--200306015

CurWharf = 3;
Include("\\script\\global\\station.lua")
---------------------------------------------------------------
function main(sel)
	Say("Hôm nay xuôi thuyền ngược dòng, lại gặp phải gió lớn, xem ra không thể cứ chèo mãi như thế này. E rằng phải lên bờ thôi, ngươi có chịu lên không? ", 2, "Ngồi thuyền/WharfFun", "Không ngồi/OnCancel");

end;

---------------------------------------------------------------
function  OnCancel()

   Say("Không tiền không thể lên thuyền! ",0)

end;

---------------------------------------------------------------
---------------------------------------------------------------
