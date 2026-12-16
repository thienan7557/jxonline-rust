--description: 中原北区 汴京府 赌徒1对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
	UTask_tr = GetTask(4);
	if (UTask_tr == 60*256+20) and (HaveItem(129) == 0) then
		Talk(8, "select", "Hôm tay ta thật là xui xẻo! Đặt ván nào thua ván đó! Bây giờ bên người chỉ còn cây kiếm cùn này thôi!", "Đoạn Kiếm! Lão huynh! Cây kiếm này huynh có bán không?", "Bán! Bán chứ! Ngưoi thật có mắt tinh tường đó! Nhiều người hỏi rồi mà ta chưa bán, vì họ không biết nhìn!", "Cần bao nhiêu tiền?", "Không mắc! Chỉ cần 500 lượng!", "Có đáng giá vậy không?", "Ngươi xem ta đã tả tơi thế này rồi! Thôi thì xem như ngươi giúp đỡ kẻ khốn khó vậy!", "Thôi cũng được! (Dù sao ta cũng đang cần nó) ")
	elseif (UTask_tr > 60*256+20) then 
		Talk(1,"","Ta không còn thứ gì đáng giá để bán nữa!")
	else
		Talk(1,"","Mấy ngày nay ta không có gì vào bụng! Lần này về thế nào cũng bị con sư tử ở nhà xé xác!")
	end
end;

function select()
	if (GetCash() >= 500) then
		Pay(500)
		AddEventItem(129)
		Msg2Player("Lấy được đoản kiếm Chuyển Hồn ")
		AddNote("Đi đến sòng bạc ở Biện Kinh, mua một thanh đoản kiếm mất 500 lượng ")
	else
		Talk(1,"","Chả lẽ ngươi cũng nghèo mạt giống ta vậy sao?")
	end
end;
