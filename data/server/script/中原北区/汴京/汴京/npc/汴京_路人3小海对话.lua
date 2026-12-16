--description: 中原北区 汴京府 路人3小海对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
	UTask_tr = GetTask(4);
	if (UTask_tr == 60*256+20) then
		UTask_trsub60 = GetByte(GetTask(28),3)
		if (UTask_trsub60 == 2) then 
			Talk(2, "", "Tiểu Hải ngoan! Mau về nhà đi, mẹ ngươi đang lo lắng cho người đấy! ", "à! Người nói với mẹ ta, ta chơi thêm một chút nữa rồi về! Nói bà ấy đừng có lo lắng!")
			SetTask(28, SetByte(GetTask(28),3,4))
			AddNote("Tìm được Tiểu Hải trong Quãng trường trong thành. Khuyên cậu ta đi về nhà ")
			Msg2Player("Tìm được Tiểu Hải trong Quãng trường trong thành. Khuyên cậu ta đi về nhà ")
		elseif (UTask_trsub60 >= 4) then 
			Talk(1,"","Ta chơi thêm chút nữa, rồi sẽ về nhanh thôi!")
		end
	else
		Talk(1,""," Cháu thích ăn nhất là kẹo hồ lô bán ở tiệm của Đường lão, nhưng mà mẹ ta không cho ta mua. Bảo rằng nếu ăn nhiều sẽ bị đau bụng.")
	end
end;
