-- 翠烟门 路人NPC 春香婆婆（翠烟门出师任务）
-- by：Dan_Deng(2003-07-27)

function main()
	UTask_cy = GetTask(6)
	if (GetFaction() == "翠烟门") then
		if (UTask_cy == 60*256+20) then				--出师任务进行中
			Talk(2,"","Bà bà! Lão bá đó đã nói cho ta nghe chân tướng sự thật, ta sẽ đưa bức thư năm đó cho Chưởng môn, mọi người xem xong sẽ hiểu nỗi khổ tâm của Sư tổ! ","Tâm nguyện năm đó của Sư tỷ, ta đã thay Sư tỷ hoàn thành, vậy cũng đã may rồi! ")
			SetTask(6,60*256+30)
		elseif (UTask_cy == 60*256) and (GetLevel() >= 50) then		--出师任务
			Talk(3,"L60_get","Người ngoài luôn có thành kiến với Thúy Yên chúng ta, ngay cả đệ tử cũng truyền rằng tổ sư sáng lập phái, do bị người yêu ruồng bỏ nên tính tình thay đổi rất nhiều, căm hận hết tất cả đàn ông trong thiên hạ, cho nên đã định ra môn quy khắc nghiệt, khiến cho các đệ tử trong môn đời đời căm ghét đàn ông.","Những môn quy này như một sợi dây luôn buộc chặt tất cả mọi người, kỳ thực vốn không phải như vậy, nguyên do trong đó người ngoài không hiểu thì mặc, tự bản thân chùng ta cũng không muốn khiến người khác thương tâm như vậy.","Làm thế nào mới có thể khiến mọi người hiểu được chân tướng sự việc này chứ?")
		else
			Talk(1,"","Từ nhỏ đã lưu lạc trong chốn giang hồ, chớp mắt đã nhiều năm trôi qua rồi ")
		end
	else
		Talk(1,"","Nhớ ngày nào ta còn ẵm Doãn chưởng môn trên tay, bây giờ đã lớn thế này rồi! Thời gian trôi qua nhanh như tên bắn! ")
	end
end;

function L60_get()
	Say("Chân tướng sự thật có liên quan đến một người trong cấm địa, chỉ có tìm được người này thì trắng đen sẽ rõ ràng",2,"Tiếp tục tìm hiểu /L60_get_yes","Hay mặc kệ không lo /L60_get_no")
end;

function L60_get_yes()
	Talk(4,"","Thân là đệ tử bổn môn, tự thấy có trách nhiệm phải tìm ra sự thật.","Ra khỏi cổng đi theo hướng Đông Bắc sẽ đến Ngọc Nữ hồ, cấm địa ở gần Ngọc Nữ hồ.","Được rồi! Ta đi đây! ","Đừng vội! Người bạn trẻ! Để bảo vệ tính mạng cho ngươi, trước khi gặp người đó cần phải có một cái khăn tơ, khăn tơ này sẽ xuất hiện trong Sơn Động của Cấm Cung."	)
	SetTask(6,60*256+10)
	AddNote("Tiếp nhận nhiệm vụ xuất sư của Thúy Yên Môn, điều tra chân tướng của cấm địa Thúy Yên môn ")
	Msg2Player("Tiếp nhận nhiệm vụ xuất sư của Thúy Yên Môn, điều tra chân tướng của cấm địa Thúy Yên môn ")
end;

function L60_get_no()
end;
