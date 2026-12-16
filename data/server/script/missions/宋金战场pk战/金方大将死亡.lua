Include("宋金战场头文件.lua");

function OnDeath()

State = GetMissionV(1) ;
if (State ~= 2) then
return
end;

--if ( GetMissionV(5) + GetMissionV(6) >= (MAX_S_COUNT + MAX_J_COUNT) * 7 / 10) then

if (GetMissionV(5) >= (MAX_S_COUNT / 2) and GetMissionV(6) >= (MAX_J_COUNT / 2)) then

	if (random(100) > 70) then
	return
	end;

	AddEventItem(195);
	Msg2Player("Bạn lấy được Nhạc Vương Kiếm! ");
end;


str1 = "<#>Kết quả chiến dịch Tống Kim: Người Tống "..GetName().."<#>Giết được đại tướng phe Kim, phe Tống giành được thắng lợi! ";
str = "<#>Tốt quá! [ "..GetName().."<#>]Giết được tướng Kim, người Tống chúng ta đã thắng trận này! ";
Msg2MSAll(1, str1);
Msg2MSGroup(1, str, 1);
resultstr = WinBonus(1,2);
str1 = str1..resultstr;
SetMissionV(2,2);
SetMissionV(1,3);
AddGlobalCountNews(str1 , 3);
CloseMission(1);
end;